# The notifier the module's timer runs: pinax decides whether a slot is due (`pinax notify --claim`, the store's days
# and time) and what there is to say (`pinax health --notify`, which applies the repeat policy); this sends it. Its
# arguments are the sender, a command given the message as one more argument. It acts on pinax's exit statuses alone,
# and says every failure, never silence (brain.nix's mkHealthNotify): notify --claim exits 0 when a slot is due and 3
# when none is; health --notify exits 0 with nothing to send, 1 with its lines, 2 when it broke.
set -u -o pipefail

if [ "$#" -eq 0 ]; then
  echo "usage: health-notify.sh SENDER [ARGS...]" >&2
  exit 2
fi

pinax notify --claim
case $? in
0) ;;
3) exit 0 ;;
*)
  "$@" 'pinax notify failed — run: pinax notify --status'
  exit 0
  ;;
esac

out=$(pinax health --notify)
case $? in
0) ;;
1) if [ -n "$out" ]; then "$@" "$out"; else "$@" 'pinax health failed — run: pinax health'; fi ;;
*) "$@" 'pinax health failed — run: pinax health' ;;
esac
exit 0
