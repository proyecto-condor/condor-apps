package org.proyectocondor.core

import org.junit.Assert.assertEquals
import org.junit.Assert.assertThrows
import org.junit.Test

class MobileCoreTest {
    @Test
    fun nativeCoreRejectsActivationWithoutVerifiedList() {
        MobileCore().use { core ->
            assertEquals(CoreStatus.NO_VERIFIED_LIST, core.status())
            assertThrows(CoreException.NoVerifiedList::class.java) { core.start() }
            assertEquals(CoreStatus.NO_VERIFIED_LIST, core.status())
            core.stop()
            core.stop()
            assertEquals(CoreStatus.NO_VERIFIED_LIST, core.status())
        }
    }

    @Test
    fun inactiveNativeCoreReturnsForwardAcrossTheBoundary() {
        MobileCore().use { core ->
            for (packet in listOf(byteArrayOf(), byteArrayOf(0, 1, -1), ByteArray(65536))) {
                assertEquals(
                    PacketAction.Forward(ForwardReason.NOT_ACTIVE),
                    core.handleDnsPacket(packet),
                )
            }
        }
    }
}
