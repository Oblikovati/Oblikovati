// SPDX-License-Identifier: GPL-2.0-only
//! Shell completion generators (bash, zsh, fish) for `oblikovati-cli` (`#4316`).

const BASH_TEMPLATE: &str = r#"_{fn_name}() {
    local cur="${COMP_WORDS[COMP_CWORD]}"
    local prev="${COMP_WORDS[COMP_CWORD-1]}"
    if [[ ${COMP_CWORD} -eq 1 ]]; then
        COMPREPLY=( $(compgen -W "new info open save-as script shell update version help" -- "$cur") )
        return 0
    fi
    case "$prev" in
        shell) COMPREPLY=( $(compgen -W "register unregister install-path" -- "$cur") ) ;;
        update) COMPREPLY=( $(compgen -W "status check download apply rollback" -- "$cur") ) ;;
        script) COMPREPLY=( $(compgen -W "run" -- "$cur") ) ;;
        new) COMPREPLY=( $(compgen -W "part assembly drawing presentation" -- "$cur") ) ;;
    esac
}
complete -F _{fn_name} {cli_name}
"#;

/// Generate a bash completion script for `cli_name`.
pub(crate) fn bash_completion(cli_name: &str) -> String {
    let fn_name = cli_name.replace('-', "_");
    BASH_TEMPLATE
        .replace("{fn_name}", &fn_name)
        .replace("{cli_name}", cli_name)
}

/// Generate a zsh completion script for `cli_name`.
pub(crate) fn zsh_completion(cli_name: &str) -> String {
    format!(
        r#"#compdef {cli_name}
_arguments '1:command:(new info open save-as script shell update version help)' '*::arg:_files'
"#
    )
}

/// Generate a fish completion script for `cli_name`.
pub(crate) fn fish_completion(cli_name: &str) -> String {
    format!(
        r#"complete -c {cli_name} -n __fish_use_subcommand -a "new info open save-as script shell update version help"
complete -c {cli_name} -n "__fish_seen_subcommand_from shell" -a "register unregister install-path"
complete -c {cli_name} -n "__fish_seen_subcommand_from update" -a "status check download apply rollback"
"#
    )
}
