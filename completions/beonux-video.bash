# SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
# SPDX-License-Identifier: MIT OR Apache-2.0
_beonux_video() {
    COMPREPLY=()
    local word=${COMP_WORDS[COMP_CWORD]}
    mapfile -t COMPREPLY < <(compgen -W '-h --help --help-all --help-gapplication' -- "$word")
}
complete -o default -F _beonux_video beonux-video
