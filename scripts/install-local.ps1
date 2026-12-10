<#
.SYNOPSIS
  Builds burner-mcp and installs this repository as a local Grok Build plugin (Windows).
.PARAMETER Destination
  Plugin directory. Defaults to ~/.cursor/plugins/local/burner.
#>
param([string]$Destination = (Join-Path $HOME '.cursor\plugins\local\burner'))

$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot -Parent
$manifest = Join-Path $root 'Cargo.toml'
$pluginDirs = '.cursor-plugin', 'agents', 'assets', 'commands', 'definitions', 'evaluation', 'hooks', 'rules', 'skills'
$pluginFiles = 'mcp.json', 'LICENSE', 'NOTICE', 'TRADEMARKS.md', 'README.md', 'CHANGELOG.md'

function Build-Server {
    $cargoBin = Join-Path $HOME '.cargo\bin'
    if (-not (Get-Command cargo -ErrorAction SilentlyContinue) -and (Test-Path $cargoBin)) {
        $env:PATH = "$cargoBin;$env:PATH"
    }
    # cargo reports progress on stderr, which Windows PowerShell 5 would turn into a terminating error.
    $ErrorActionPreference = 'Continue'
    cargo build --release --locked -p burner-mcp --manifest-path $manifest
    if ($LASTEXITCODE -ne 0) { throw 'cargo build failed' }
    $target = (cargo metadata --format-version 1 --no-deps --manifest-path $manifest | ConvertFrom-Json).target_directory
    Copy-Item (Join-Path $target 'release\burner-mcp.exe') (Join-Path $root 'bin\burner-mcp.exe') -Force
}

function Copy-Plugin {
    New-Item -ItemType Directory -Force (Join-Path $Destination 'bin') | Out-Null
    $codes = foreach ($dir in $pluginDirs) {
        robocopy (Join-Path $root $dir) (Join-Path $Destination $dir) /MIR /NFL /NDL /NJH /NJS /NP | Out-Null
        $LASTEXITCODE
    }
    $worst = ($codes | Measure-Object -Maximum).Maximum
    if ($worst -ge 8) { throw "robocopy failed with exit code $worst" }
    $pluginFiles | ForEach-Object { Copy-Item (Join-Path $root $_) (Join-Path $Destination $_) -Force }
    Install-Binary
}

# Grok Build keeps the server running, and Windows cannot overwrite a running .exe but can rename it.
# Each renamed copy gets a unique name because older servers may still hold earlier ones;
# copies that are no longer running are removed on the next install.
function Install-Binary {
    $target = Join-Path $Destination 'bin\burner-mcp.exe'
    Get-ChildItem "$target.old*" -ErrorAction SilentlyContinue | Remove-Item -Force -ErrorAction SilentlyContinue
    if (Test-Path $target) { Move-Item $target "$target.old-$(Get-Date -Format yyyyMMddHHmmss)" }
    Copy-Item (Join-Path $root 'bin\burner-mcp.exe') $target -Force
}

# On Windows the installed copy launches the .exe directly instead of relying on extension resolution.
function Set-WindowsCommand {
    $path = Join-Path $Destination 'mcp.json'
    $config = Get-Content $path -Raw | ConvertFrom-Json
    $config.mcpServers.'burner-mcp'.command = '${CURSOR_PLUGIN_ROOT}/bin/burner-mcp.exe'
    $json = $config | ConvertTo-Json -Depth 10
    [IO.File]::WriteAllText($path, $json, (New-Object Text.UTF8Encoding $false))

    $hooksPath = Join-Path $Destination 'hooks\hooks.json'
    $hooks = Get-Content $hooksPath -Raw | ConvertFrom-Json
    $hooks.hooks.stop[0].command = 'bin/burner-mcp.exe hook stop'
    $hooksJson = $hooks | ConvertTo-Json -Depth 10
    [IO.File]::WriteAllText($hooksPath, $hooksJson, (New-Object Text.UTF8Encoding $false))
}

Build-Server
Copy-Plugin
Set-WindowsCommand
& (Join-Path $Destination 'bin\burner-mcp.exe') --version
Write-Host "Installed to $Destination. Reload the Grok Build window to load the plugin."
