# Source this file in an interactive shell to pass port patterns literally.
if [ -n "${ZSH_VERSION-}" ]; then
    alias whatport='noglob whatport'
elif [ -n "${BASH_VERSION-}" ]; then
    _whatport_run() {
        case $_whatport_flags in
            *f*) ;;
            *) set +f ;;
        esac
        unset _whatport_flags
        command whatport "$@"
    }
    alias whatport='_whatport_flags=$-; set -f; _whatport_run'
fi
