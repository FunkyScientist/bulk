//! `bulk init <shell>`: lets the finder's Ctrl+J change your shell's folder. A
//! program can't change the folder of the shell that started it, so the wrapper
//! names a file in BULK_JUMP, runs bulk, and goes to whatever bulk wrote there.

use std::path::PathBuf;

use clap::ValueEnum;

use crate::out;

const VAR: &str = "BULK_JUMP";

#[derive(Clone, Copy, ValueEnum)]
pub enum Shell {
    #[value(alias = "pwsh")]
    Powershell,
    Bash,
    Zsh,
    Cmd,
}

pub const INIT_HELP: &str = "\
Sets up your shell so Ctrl+J in `bulk find` (and Enter with --jump) goes to the
highlighted folder, or the folder of the highlighted file.

  PowerShell   add to $PROFILE:     Invoke-Expression (& bulk init powershell | Out-String)
  bash, zsh    add to ~/.bashrc:    eval \"$(bulk init bash)\"
  cmd          run once:            bulk init cmd   (and follow what it says)";

/// Where Ctrl+J goes: into the wrapper's file, or printed when there's no wrapper.
pub fn jump(dir: &str) -> anyhow::Result<()> {
    match std::env::var_os(VAR) {
        Some(f) if !f.is_empty() => std::fs::write(f, dir)?,
        _ => {
            println!("{dir}");
            eprintln!(
                "{}",
                out::dim("Run `bulk init --help` to have Ctrl+J go there in your shell.")
            );
        }
    }
    Ok(())
}

pub fn init(shell: Shell) -> anyhow::Result<()> {
    let exe = std::env::current_exe()?.to_string_lossy().into_owned();
    match shell {
        Shell::Powershell => print!(
            "\
function bulk {{
    $f = [IO.Path]::GetTempFileName()
    $env:{VAR} = $f
    try {{ & '{exe}' @args }} finally {{ $env:{VAR} = $null }}
    $d = [IO.File]::ReadAllText($f)
    Remove-Item -LiteralPath $f -ErrorAction SilentlyContinue
    if ($d) {{ Set-Location -LiteralPath $d }}
}}
",
            exe = exe.replace('\'', "''")
        ),
        Shell::Bash | Shell::Zsh => print!(
            "\
__bulk_exe=\"$(cygpath -u '{exe}')\"
bulk() {{
    local f d s
    f=\"$(mktemp)\" || return
    {VAR}=\"$(cygpath -w \"$f\")\" \"$__bulk_exe\" \"$@\"
    s=$?
    d=\"$(cat \"$f\")\"
    rm -f \"$f\"
    if [ -n \"$d\" ]; then cd \"$(cygpath -u \"$d\")\" || return; fi
    return $s
}}
",
            exe = exe.replace('\'', "'\\''")
        ),
        Shell::Cmd => {
            let bat = cmd_file();
            std::fs::create_dir_all(bat.parent().unwrap())?;
            std::fs::write(&bat, cmd_script(&exe))?;
            let bat = bat.display();
            println!("Wrote {bat}\n");
            println!("To use it in this window:");
            println!("  doskey bulk=\"{bat}\" $*\n");
            println!(
                "To have it in every cmd window (this replaces any AutoRun you already have):"
            );
            println!(
                "  reg add \"HKCU\\Software\\Microsoft\\Command Processor\" /v AutoRun /f /d \
                 \"if exist \\\"{bat}\\\" doskey bulk=\\\"{bat}\\\" $*\""
            );
        }
    }
    Ok(())
}

fn cmd_file() -> PathBuf {
    bulk_core::snapshot::root()
        .with_file_name("shell")
        .join("bulk.cmd")
}

/// cmd has no functions, but a batch file run from the prompt can change its
/// folder. This file and the jump file are UTF-8, and cmd decodes both in the
/// current code page, so it switches to UTF-8 for the rest of the file and
/// switches back on the last line. Variables expand when a line is read, so
/// nothing that sets one sits in a ( ) block with its use.
fn cmd_script(exe: &str) -> String {
    format!(
        "\
@echo off
setlocal
for /f \"tokens=2 delims=:.\" %%c in ('chcp') do set \"bulk_cp=%%c\"
chcp 65001 >nul
rem Written by `bulk init cmd`: runs bulk, then goes where Ctrl+J picked.
set \"{VAR}=%TEMP%\\bulk-jump-%RANDOM%%RANDOM%.txt\"
\"{exe}\" %*
set \"bulk_rc=%errorlevel%\"
set \"bulk_dir=\"
if exist \"%{VAR}%\" for /f \"usebackq delims=\" %%d in (\"%{VAR}%\") do set \"bulk_dir=%%d\"
if exist \"%{VAR}%\" del \"%{VAR}%\"
if not defined bulk_dir (endlocal & chcp %bulk_cp% >nul & exit /b %bulk_rc%)
endlocal & cd /d \"%bulk_dir%\" & chcp %bulk_cp% >nul & exit /b %bulk_rc%
"
    )
    .replace('\n', "\r\n")
}
