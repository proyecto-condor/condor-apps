#!/usr/bin/env bash
# Checks the Android app on the connected phone or emulator and keeps a screenshot of each step.
set -uo pipefail

usage() {
  cat <<'USAGE'
Usage: tools/android-compat.sh [--reboot] <apk> <output-dir>

Installs <apk> on the one device `adb` sees (ANDROID_SERIAL picks among several) and checks:
open, turn on, block a listed test domain, keep resolving a normal one, memory of the VPN
process and turn off. --reboot also restarts the device and checks protection comes back.
Writes <output-dir>/android-<api>/ with the screenshots and result.txt. Wipes the app's data.

Needs: ANDROID_HOME, or adb on the PATH.
USAGE
}

reboot=0
if [[ ${1:-} == --reboot ]]; then reboot=1; shift; fi
[[ $# -eq 2 ]] || { usage >&2; exit 2; }
apk=$1
adb=${ANDROID_HOME:+$ANDROID_HOME/platform-tools/}adb
# Git Bash would rewrite the device's /sdcard paths into Windows ones.
export MSYS_NO_PATHCONV=1
app=org.proyectocondor.app
listed=pagos-banco.test

api=$("$adb" shell getprop ro.build.version.sdk | tr -d '\r')
release=$("$adb" shell getprop ro.build.version.release | tr -d '\r')
[[ -n $api ]] || { echo "no device" >&2; exit 1; }
out="$2/android-$api"
mkdir -p "$out"
result="$out/result.txt"
echo "Android $release (API $api), $("$adb" shell getprop ro.product.cpu.abi | tr -d '\r')" >"$result"
failures=0

check() { # name, command...
  local name=$1
  shift
  if "$@"; then echo "ok    $name" | tee -a "$result"; else
    echo "FAIL  $name" | tee -a "$result"
    failures=$((failures + 1))
  fi
}
shot() { "$adb" exec-out screencap -p >"$out/$1.png"; }
# Android 5 dumps every non-ASCII letter as "?", so both sides are compared that way.
plain() { LC_ALL=C sed 's/[^ -~\r\t]\{1,\}/?/g'; }
screen() { "$adb" shell uiautomator dump /data/local/tmp/condor.xml >/dev/null 2>&1 && "$adb" shell cat /data/local/tmp/condor.xml | plain; }
# Waits until the screen shows the text.
shows() {
  for _ in $(seq 1 20); do
    screen | grep -qF "$(plain <<<"$1")" && return 0
    read -r -t 2 <> <(:)
  done
  return 1
}
# Taps the middle of the view whose text or description is exactly $1 (tap) or matches $1 (tap_bounds).
tap() {
  local label
  label=$(plain <<<"$1")
  shows "\"$1\"" && tap_bounds "(text|content-desc)=\"${label//\?/.}\""
}
tap_bounds() {
  local bounds
  bounds=$(screen | tr '>' '\n' | grep -E "$1" | grep -oE 'bounds="\[[0-9]+,[0-9]+\]\[[0-9]+,[0-9]+\]"' | head -1)
  [[ $bounds =~ \[([0-9]+),([0-9]+)\]\[([0-9]+),([0-9]+)\] ]] || return 1
  "$adb" shell input tap $(((BASH_REMATCH[1] + BASH_REMATCH[3]) / 2)) $(((BASH_REMATCH[2] + BASH_REMATCH[4]) / 2))
}
# The system's VPN consent dialog, on versions where appops cannot grant it up front.
accept_vpn() {
  screen | grep -q com.android.vpndialogs && tap_bounds 'resource-id="android:id/button1"'
}
# Newer pings write no space before an IPv6 address.
resolves() {
  local answer
  answer=$("$adb" shell ping -c 1 -W 3 "$1" 2>&1)
  grep -qE "^PING $1 ?\(" <<<"$answer" && return 0
  echo "info  ping $1: $(head -1 <<<"$answer")" >>"$result"
  return 1
}
log() { "$adb" logcat -d -v time >>"$out/logcat.txt" 2>&1; }
running() { "$adb" shell dumpsys activity services "$app" | grep -q CondorVpnService; }
open_app() { "$adb" shell am start -W -n "$app/.MainActivity" >/dev/null; }
crashes() { "$adb" logcat -d -b crash 2>/dev/null | grep -q "$app"; }
no_crash() { ! crashes; }

"$adb" logcat -b crash -c 2>/dev/null
"$adb" uninstall "$app" >/dev/null 2>&1
check "installs" "$adb" install -r "$apk"
# The system's VPN consent and, from Android 13, the notification permission, granted up front.
"$adb" shell appops set "$app" ACTIVATE_VPN allow >/dev/null 2>&1
((api >= 33)) && "$adb" shell pm grant "$app" android.permission.POST_NOTIFICATIONS

# Still screen: no loops in the screenshots.
"$adb" shell settings put global animator_duration_scale 0

open_app
check "opens" shows "Protección desactivada"
shot 1-off
screen >"$out/screen.xml"

tap "Activar protección"
accept_vpn
check "turns on" shows "Protección activa"
check "a normal site still resolves" resolves example.com
"$adb" shell ping -c 1 -W 3 "$listed" >/dev/null 2>&1
check "counts and shows the blocked site" shows "pagos-banco[.]test"
shot 2-on
log

# Before Android 7 there is no `cmd statusbar`, and adb does not report that it failed.
if ((api >= 24)); then "$adb" shell cmd statusbar expand-notifications >/dev/null 2>&1
else
  # Android 5 leaves the shade half open while animations are off.
  "$adb" shell input keyevent KEYCODE_HOME
  "$adb" shell settings put global animator_duration_scale 1
  "$adb" shell input swipe 200 1 200 1000 300
fi
check "notifies the block" shows "Sitio bloqueado"
shot 3-notification
"$adb" shell input keyevent KEYCODE_BACK
"$adb" shell settings put global animator_duration_scale 0

"$adb" shell dumpsys meminfo "$app:condor_mobile" >"$out/meminfo.txt"
memory=$(grep -m1 -E "TOTAL" "$out/meminfo.txt" | awk '{for (i = 1; i <= NF; i++) if ($i ~ /^[0-9]+$/) { print $i; exit }}')
echo "info  VPN process memory (PSS): ${memory:-unknown} KB" | tee -a "$result"

open_app
tap "Ajustes"
check "opens the settings" shows "Enviar sitios nuevos"
shot 4-settings
"$adb" shell input keyevent KEYCODE_BACK

if ((reboot)); then
  # A reboot from adb can lose a permission the system has not written down yet.
  "$adb" shell appops write-settings >/dev/null 2>&1
  "$adb" logcat -c 2>/dev/null
  "$adb" reboot
  "$adb" wait-for-device
  for _ in $(seq 1 180); do
    [[ $("$adb" shell getprop sys.boot_completed 2>/dev/null | tr -d '\r') == 1 ]] && break
    read -r -t 5 <> <(:)
  done
  came_back() {
    for _ in $(seq 1 60); do
      running && return 0
      read -r -t 2 <> <(:)
    done
    return 1
  }
  check "comes back after a restart" came_back
  "$adb" shell input keyevent KEYCODE_WAKEUP
  "$adb" shell wm dismiss-keyguard >/dev/null 2>&1
fi

open_app
shows "Protección activa"
tap "Desactivar protección"
check "turns off" shows "Protección desactivada"
check "the normal DNS is back" resolves example.com
shot 5-off-again
check "no crash" no_crash
log

echo "$failures failed" | tee -a "$result"
exit $((failures > 0))
