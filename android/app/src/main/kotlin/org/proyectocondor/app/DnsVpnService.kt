package org.proyectocondor.app

import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.content.Intent
import android.net.ConnectivityManager
import android.net.LinkProperties
import android.net.Network
import android.net.NetworkCapabilities
import android.net.NetworkRequest
import android.net.VpnService
import android.os.Build
import android.os.Handler
import android.os.Looper
import android.os.ParcelFileDescriptor
import android.system.Os
import android.system.OsConstants
import android.system.StructPollfd
import java.io.IOException
import java.net.InetSocketAddress
import org.proyectocondor.core.CoreException
import org.proyectocondor.core.MobileCore
import org.proyectocondor.core.PacketAction
import org.proyectocondor.core.ForwardReason
import org.proyectocondor.vpn.AndroidNetworkReadiness
import org.proyectocondor.vpn.DnsPacket
import org.proyectocondor.vpn.NetworkReadiness
import org.proyectocondor.vpn.OriginalDnsForwarder

class DnsVpnService : VpnService() {
    private val main = Handler(Looper.getMainLooper())
    @Volatile private var running = false
    @Volatile private var tunnel: ParcelFileDescriptor? = null
    @Volatile private var forwarder: OriginalDnsForwarder? = null
    private var worker: Thread? = null
    private var callback: ConnectivityManager.NetworkCallback? = null
    private val connectivity get() = getSystemService(ConnectivityManager::class.java)

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        if (intent?.action == ACTION_STOP) {
            shutdown(ProtectionStatus.INACTIVE)
            return START_NOT_STICKY
        }
        if (running || worker?.isAlive == true) return START_NOT_STICKY
        if (prepare(this) != null) {
            shutdown(ProtectionStatus.CONSENT_DENIED)
            return START_NOT_STICKY
        }
        val ready = AndroidNetworkReadiness(connectivity).read()
        val failure = networkFailure(ready)
        if (failure != null || ready !is NetworkReadiness.Ready) {
            shutdown(failure ?: ProtectionStatus.NO_NETWORK)
            return START_NOT_STICKY
        }
        ProtectionState.update(ProtectionStatus.STARTING)
        try {
            startForeground(NOTIFICATION_ID, notification(R.string.status_starting))
        } catch (_: RuntimeException) {
            shutdown(ProtectionStatus.CORE_UNAVAILABLE)
            return START_NOT_STICKY
        }
        running = true
        worker = Thread({ serve(ready) }, "condor-dns").also { it.start() }
        return START_NOT_STICKY
    }

    private fun serve(ready: NetworkReadiness.Ready) {
        val owner = Thread.currentThread()
        var outcome = ProtectionStatus.CONNECTION_LOST
        try {
            MobileCore().use { core ->
                // No tunnel or resolver socket may exist before this rejects an unverified list.
                core.start()
                val network = connectivity.activeNetwork?.takeIf { it.networkHandle == ready.networkHandle }
                    ?: throw IOException("Original network unavailable")
                OriginalDnsForwarder(ready.dnsServers.map { InetSocketAddress(it, 53) }) { socket ->
                    if (!protect(socket)) throw IOException("Cannot protect DNS socket")
                    network.bindSocket(socket)
                }.use { dns ->
                    forwarder = dns
                    if (!running) return
                    val current = AndroidNetworkReadiness(connectivity).read()
                    if (current !is NetworkReadiness.Ready || current.networkHandle != ready.networkHandle ||
                        current.dnsServers != ready.dnsServers) throw IOException("Network changed")
                    val descriptor = Builder().setSession(getString(R.string.app_name))
                        .addAddress(DnsPacket.CLIENT_ADDRESS, 32)
                        .addDnsServer(DnsPacket.DNS_ADDRESS)
                        .addRoute(DnsPacket.DNS_ADDRESS, 32)
                        .allowFamily(OsConstants.AF_INET6)
                        .setUnderlyingNetworks(arrayOf(network))
                        .setMtu(1500)
                        .establish() ?: throw IOException("VPN permission unavailable")
                    tunnel = descriptor
                    if (!running) {
                        descriptor.close()
                        return
                    }
                    main.post {
                        if (running && worker === owner) {
                            watch(network, ready, owner)
                            if (!running) return@post
                            ProtectionState.update(ProtectionStatus.ACTIVE)
                            startForeground(NOTIFICATION_ID, notification(R.string.status_active))
                        }
                    }
                    pump(descriptor, core, dns)
                }
            }
        } catch (_: CoreException.NoVerifiedList) {
            outcome = ProtectionStatus.NO_LIST
        } catch (_: LinkageError) {
            outcome = ProtectionStatus.CORE_UNAVAILABLE
        } catch (_: Exception) {
            // Transport/core failures release the tunnel; exception text may contain private addresses.
            outcome = ProtectionStatus.CONNECTION_LOST
        } finally {
            main.post { if (running && worker === owner) shutdown(outcome) }
        }
    }

    private fun pump(descriptor: ParcelFileDescriptor, core: MobileCore, dns: OriginalDnsForwarder) {
        val fd = descriptor.fileDescriptor
        val poll = StructPollfd().apply { this.fd = fd; events = OsConstants.POLLIN.toShort() }
        val bytes = ByteArray(65535)
        // Duplicated descriptors give each stream its own close lifecycle.
        ParcelFileDescriptor.AutoCloseInputStream(ParcelFileDescriptor.dup(fd)).use { input ->
            ParcelFileDescriptor.AutoCloseOutputStream(ParcelFileDescriptor.dup(fd)).use { output ->
                while (running) {
                    if (Os.poll(arrayOf(poll), 250) == 0) continue
                    if (poll.revents.toInt() and OsConstants.POLLIN == 0) throw IOException("Tunnel unavailable")
                    val count = input.read(bytes)
                    if (count <= 0) throw IOException("Tunnel closed")
                    val packet = DnsPacket.parse(bytes.copyOf(count))
                    val response = when (val action = core.handleDnsPacket(packet.payload)) {
                        is PacketAction.Forward -> {
                            if (action.reason == ForwardReason.CORE_UNAVAILABLE || action.reason == ForwardReason.NOT_ACTIVE) {
                                throw IOException("Core stopped")
                            }
                            dns.exchange(packet.payload)
                        }
                        is PacketAction.Respond -> action.packet
                    }
                    output.write(packet.response(response))
                }
            }
        }
    }

    private fun watch(network: Network, ready: NetworkReadiness.Ready, owner: Thread) {
        val observer = object : ConnectivityManager.NetworkCallback() {
            override fun onLost(lost: Network) {
                if (lost == network) main.post { if (running && worker === owner) shutdown(ProtectionStatus.CONNECTION_LOST) }
            }
            override fun onLinkPropertiesChanged(changed: Network, properties: LinkProperties) {
                if (changed != network) return
                val encrypted = Build.VERSION.SDK_INT >= Build.VERSION_CODES.P &&
                    (properties.privateDnsServerName != null || properties.isPrivateDnsActive)
                if (encrypted || properties.dnsServers != ready.dnsServers) {
                    main.post { if (running && worker === owner) shutdown(ProtectionStatus.CONNECTION_LOST) }
                }
            }
        }
        try {
            connectivity.registerNetworkCallback(NetworkRequest.Builder()
                .addCapability(NetworkCapabilities.NET_CAPABILITY_INTERNET)
                .addCapability(NetworkCapabilities.NET_CAPABILITY_NOT_VPN).build(), observer)
            callback = observer
        } catch (_: RuntimeException) {
            shutdown(ProtectionStatus.CONNECTION_LOST)
        }
    }

    private fun notification(text: Int): Notification {
        val manager = getSystemService(NotificationManager::class.java)
        manager.createNotificationChannel(NotificationChannel(CHANNEL, getString(R.string.app_name), NotificationManager.IMPORTANCE_LOW))
        val open = PendingIntent.getActivity(this, 0, Intent(this, MainActivity::class.java), PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT)
        val stop = PendingIntent.getService(this, 1, Intent(this, DnsVpnService::class.java).setAction(ACTION_STOP), PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT)
        return Notification.Builder(this, CHANNEL).setSmallIcon(R.drawable.ic_shield)
            .setContentTitle(getString(R.string.app_name)).setContentText(getString(text))
            .setContentIntent(open).setOngoing(true)
            .addAction(Notification.Action.Builder(null, getString(R.string.stop_protection), stop).build()).build()
    }

    private fun shutdown(status: ProtectionStatus) {
        running = false
        forwarder?.close()
        forwarder = null
        try { tunnel?.close() } catch (_: IOException) { stopSelf() }
        tunnel = null
        callback?.let { connectivity.unregisterNetworkCallback(it) }
        callback = null
        ProtectionState.update(status)
        stopForeground(STOP_FOREGROUND_REMOVE)
        stopSelf()
    }

    override fun onRevoke() { main.post { shutdown(ProtectionStatus.CONSENT_DENIED) } }

    override fun onDestroy() {
        if (running) shutdown(ProtectionStatus.INACTIVE)
        super.onDestroy()
    }

    companion object {
        const val ACTION_STOP = "org.proyectocondor.app.STOP"
        private const val CHANNEL = "protection"
        private const val NOTIFICATION_ID = 1
    }
}
