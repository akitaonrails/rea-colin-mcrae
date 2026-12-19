# rea-launcher-sdk scripts/private-audio.sh: source it (POSIX sh) in a headless
# game-run harness to give the game a PRIVATE PipeWire with one null sink.
# It fails closed: it never talks to the desktop's sound server, and its
# wireplumber watches no real sound card.
#
#   . sdk/scripts/private-audio.sh   # sets REA_PA_RT and PULSE_SERVER, defines privaudio_stop
#   ... run the game (it plays into the null sink) ...
#   privaudio_stop
#
# Never start pipewire/wireplumber/pipewire-pulse by hand, and never run a
# bare pactl: a container such as the gaming distrobox inherits the host's
# PULSE_SERVER and shares /run/user/<uid>, so `pactl set-default-sink` reached
# the owner's desktop and muted it (2026-12-14). Every pactl here names the
# private socket with --server, and the script aborts unless `pactl info`
# reports that socket. REA_PA_TMP overrides /tmp (tests).
unset PULSE_SERVER PIPEWIRE_REMOTE PIPEWIRE_RUNTIME_DIR PULSE_RUNTIME_PATH
REA_PA_RT=$(mktemp -d "${REA_PA_TMP:-/tmp}/rea-pa.XXXXXX") || exit 1
chmod 700 "$REA_PA_RT"
case $REA_PA_RT in /run/user/*) echo "privaudio: refusing a shared runtime dir" >&2; exit 1 ;; esac
mkdir -p "$REA_PA_RT/cfg/wireplumber/wireplumber.conf.d"
cat > "$REA_PA_RT/cfg/wireplumber/wireplumber.conf.d/90-no-devices.conf" <<'C'
wireplumber.profiles = { main = { monitor.alsa = disabled, monitor.alsa-midi = disabled, monitor.bluez = disabled, monitor.bluez-midi = disabled, monitor.libcamera = disabled, monitor.v4l2 = disabled } }
C
# Each server is started directly (no wrapper function or setsid, which would
# fork), so $! is the server itself and privaudio_stop ends it.
env XDG_RUNTIME_DIR="$REA_PA_RT" XDG_CONFIG_HOME="$REA_PA_RT/cfg" DBUS_SESSION_BUS_ADDRESS=disabled: pipewire >"$REA_PA_RT/pw.log" 2>&1 & REA_PA_P1=$!
sleep 0.7
env XDG_RUNTIME_DIR="$REA_PA_RT" XDG_CONFIG_HOME="$REA_PA_RT/cfg" DBUS_SESSION_BUS_ADDRESS=disabled: wireplumber >"$REA_PA_RT/wp.log" 2>&1 & REA_PA_P2=$!
sleep 0.7
env XDG_RUNTIME_DIR="$REA_PA_RT" XDG_CONFIG_HOME="$REA_PA_RT/cfg" DBUS_SESSION_BUS_ADDRESS=disabled: pipewire-pulse >"$REA_PA_RT/pp.log" 2>&1 & REA_PA_P3=$!
export PULSE_SERVER="unix:$REA_PA_RT/pulse/native"
privaudio_stop() {
  kill "$REA_PA_P3" "$REA_PA_P2" "$REA_PA_P1" 2>/dev/null
  wait "$REA_PA_P3" "$REA_PA_P2" "$REA_PA_P1" 2>/dev/null
  rm -rf "$REA_PA_RT"
}
_pa_ok=''
for _i in 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20; do
  [ -S "$REA_PA_RT/pulse/native" ] && pactl --server "$PULSE_SERVER" info >/dev/null 2>&1 && { _pa_ok=1; break; }
  sleep 0.5
done
# Fail closed: the server we reach must be the private socket.
if [ -z "$_pa_ok" ] || ! pactl --server "$PULSE_SERVER" info 2>/dev/null | grep -q "Server String: .*$REA_PA_RT"; then
  echo "privaudio: private server not reachable; refusing to touch audio" >&2
  privaudio_stop; exit 1
fi
pactl --server "$PULSE_SERVER" load-module module-null-sink sink_name=rea_null >/dev/null
pactl --server "$PULSE_SERVER" set-default-sink rea_null
