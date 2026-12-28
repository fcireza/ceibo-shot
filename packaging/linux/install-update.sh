#!/bin/sh
# Installed by the .deb and .rpm as /usr/lib/ceibo-shot/install-update (root, 0755) and run as root
# by pkexec, with the package on its standard input. Any local process can ask to run it, so no
# argument is trusted. $1 is deb or rpm, $2 the SHA-256 of the bytes the app verified.
# The package only ever exists in a folder that root created (umask 077), and it is checked on that
# copy: nothing the user does can swap it. The package manager writes to a file, because the app may
# quit in the middle. Its own failures never exit 126 or 127, which are pkexec's; otherwise it ends
# with the package manager's code.
# Everything is inside main, read whole before it runs: the update replaces this very file.

# Whole seconds since boot.
uptime_seconds() {
    read -r seconds _ < /proc/uptime
    echo "${seconds%.*}"
}

main() {
    PATH=/usr/sbin:/usr/bin:/sbin:/bin
    export PATH
    export DEBIAN_FRONTEND=noninteractive
    umask 077
    [ "$#" -eq 2 ] || return 64
    case $1 in
    deb | rpm) ;;
    *) return 64 ;;
    esac
    # Listed one by one: a range may follow the locale.
    case $2 in
    *[!0123456789abcdef]*) return 64 ;;
    esac
    [ "${#2}" -eq 64 ] || return 64
    directory=$(mktemp -d /tmp/ceibo-shot-update.XXXXXXXX) || return 73
    trap 'rm -rf "$directory"' EXIT
    trap 'exit 75' HUP INT TERM
    package=$directory/ceibo-shot.$1
    cat > "$package" || { echo "no se pudo guardar el paquete" >&2; return 74; }
    echo "$2  $package" | /usr/bin/sha256sum --check --status || { echo "el paquete que llegó no es el verificado" >&2; return 65; }
    umask 022
    case $1 in
    deb) tool=/usr/bin/apt-get ;;
    rpm) tool=/usr/bin/dnf ;;
    esac
    [ -x "$tool" ] || { echo "falta $tool" >&2; return 69; }
    # Another package manager is waited for up to 120 s in all. apt waits for the dpkg lock by
    # itself, but fails at once on the lock of its download folder: that one is retried.
    deadline=$(($(uptime_seconds) + 120))
    while :; do
        left=$((deadline - $(uptime_seconds)))
        [ "$left" -gt 0 ] || left=0
        case $1 in
        deb) /usr/bin/apt-get -o DPkg::Lock::Timeout="$left" install -y --no-remove "$package" ;;
        rpm) /usr/bin/dnf install -y "$package" ;;
        esac < /dev/null > "$directory/log" 2>&1
        status=$?
        [ "$status" -ne 0 ] && [ "$1" = deb ] && [ "$left" -gt 0 ] &&
            grep -qF /var/cache/apt/archives/lock "$directory/log" || break
        sleep 1
    done
    cat "$directory/log" >&2
    case $status in
    126 | 127) return 70 ;;
    esac
    return "$status"
}

main "$@"; exit
