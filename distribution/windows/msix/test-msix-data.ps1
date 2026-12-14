# Disposable CI account only. Observe real files from unpackaged PowerShell/Node.
[CmdletBinding()]
param([Parameter(Mandatory)] [string] $Alias,
      [Parameter(Mandatory)] [string] $Version,
      [Parameter(Mandatory)] $Package,
      [Parameter(Mandatory)] [string] $EvidencePath)
$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest
$roaming = Join-Path $env:APPDATA 'Claude'
$claudePackage = Join-Path $env:LOCALAPPDATA 'Packages\Claude_pzs8sxrjxfjjc'
$cached = Join-Path $claudePackage 'LocalCache\Roaming\Claude'
$claudeData = Join-Path $env:LOCALAPPDATA 'Claude-Data\anthropicpbc.claude_fnn82j28hfe8t'
$codex = Join-Path $env:USERPROFILE '.codex'
$records = Join-Path $env:LOCALAPPDATA 'GIL\project-state-v1'
$bindings = Join-Path $env:LOCALAPPDATA 'GIL\monitor-bindings-v1'
$fixture = Join-Path $env:USERPROFILE ('gil-msix-fixture-' + [guid]::NewGuid().ToString('N'))
$owned = @($roaming, $claudePackage, $claudeData, $codex, $records, $bindings, $fixture)
foreach ($path in $owned) {
    if (Test-Path -LiteralPath $path) {
        $entries = @(Get-Item -LiteralPath $path) + @(Get-ChildItem -LiteralPath $path -Recurse -Force)
        if ($entries | Where-Object { -not $_.PSIsContainer -or ($_.Attributes -band [IO.FileAttributes]::ReparsePoint) }) {
            throw "Existing fixture data or link: $path; use a disposable account"
        }
    }
}
if ($env:CODEX_HOME) { throw 'CODEX_HOME must be unset for the disposable account check' }
$configs = @((Join-Path $roaming 'claude_desktop_config.json'), (Join-Path $cached 'claude_desktop_config.json'),
    (Join-Path $claudeData 'claude_desktop_config.json'))
$codexConfig = Join-Path $codex 'config.toml'
$original = '{"theme":"dark","mcpServers":{"keep":{"command":"fixture-only","args":["keep-me"]}}}'
$toml = "# preserve this comment`nmodel = 'fixture-model'`n`n[mcp_servers.keep]`ncommand = 'fixture-only'`nargs = ['keep-me']`n"
$projectEvidence = Join-Path $fixture 'project-evidence.json'
$checks = [Collections.Generic.List[string]]::new()
function Invoke-Gil([string[]] $Arguments) {
    $output = (& $Alias @Arguments 2>&1) -join "`n"
    if ($LASTEXITCODE -ne 0) { throw "gil $Arguments failed: $output" }
    return $output
}
function Assert-Claude([bool] $Registered, [bool] $Preserved) {
    foreach ($path in $configs) {
        $data = Get-Content -LiteralPath $path -Raw | ConvertFrom-Json -AsHashtable
        if ($Registered) {
            if ($data.mcpServers.gil.command -ne $Alias -or ($data.mcpServers.gil.args -join ' ') -ne 'mcp --serve') { throw 'Incorrect real Claude registration' }
        } elseif ($data.mcpServers.ContainsKey('gil')) { throw 'GIL entry remained after unregister' }
        if ($Preserved -and ($data.theme -ne 'dark' -or $data.mcpServers.keep.command -ne 'fixture-only' -or ($data.mcpServers.keep.args -join '') -ne 'keep-me')) {
            throw 'Unrelated Claude configuration was changed'
        }
    }
}
try {
    foreach ($dir in @($roaming, $cached, $claudeData, $codex, $fixture)) { New-Item -ItemType Directory -Path $dir -Force | Out-Null }
    # An initialized Host has preferences even when its MCP config has never been created.
    foreach ($dir in @($roaming, $cached, $claudeData)) { [IO.File]::WriteAllText((Join-Path $dir 'preferences.json'), '{}') }
    # Missing files must be newly created in the real Host directories, not only updated in place.
    Invoke-Gil -Arguments @('install', '--no-wait') | Write-Host
    Assert-Claude $true $false
    if (-not (Test-Path -LiteralPath $codexConfig)) { throw 'Default Codex config was not created' }
    Invoke-Gil -Arguments @('uninstall') | Write-Host
    Assert-Claude $false $false
    $checks.Add('fresh real Claude/Codex configs created and GIL registration removed')

    foreach ($path in $configs) { [IO.File]::WriteAllText($path, $original) }
    [IO.File]::WriteAllText($codexConfig, $toml)
    Invoke-Gil -Arguments @('install', '--no-wait') | Write-Host
    Assert-Claude $true $true
    $codexInstalled = Get-Content -LiteralPath $codexConfig -Raw
    if (-not $codexInstalled.StartsWith($toml) -or -not $codexInstalled.Contains('[mcp_servers.gil]')) { throw 'Codex settings/comment preservation failed' }
    foreach ($path in @($configs) + @($codexConfig)) {
        $expected = if ($path -eq $codexConfig) { $toml } else { $original }
        $backups = @(Get-ChildItem -LiteralPath (Split-Path $path) -Filter ((Split-Path $path -Leaf) + '.bak-*'))
        if (-not ($backups | Where-Object { [IO.File]::ReadAllText($_.FullName) -ceq $expected })) { throw 'Exact original backup missing' }
    }
    $before = @{}; foreach ($path in @($configs) + @($codexConfig)) { $before[$path] = (Get-FileHash $path).Hash }
    Invoke-Gil -Arguments @('install', '--no-wait') | Write-Host
    foreach ($path in $before.Keys) { if ((Get-FileHash $path).Hash -ne $before[$path]) { throw 'Repeated install changed a matching config' } }
    $doctor = Invoke-Gil -Arguments @('doctor')
    if ($doctor -notmatch 'claude-desktop: OK' -or $doctor -notmatch 'codex: OK') { throw 'Registered fixture doctor failed' }
    $checks.Add('unrelated settings and exact backups preserved; repeat install unchanged; doctor registered')
    Invoke-Gil -Arguments @('uninstall') | Write-Host
    Assert-Claude $false $true
    if ((Get-Content -LiteralPath $codexConfig -Raw).TrimEnd() -cne $toml.TrimEnd()) { throw 'Codex unregister changed unrelated content' }
    $checks.Add('gil uninstall removes only GIL registration and retains other settings/backups')

    # Unsupported custom AppData targets must fail before writing any Host registration.
    $env:CODEX_HOME = Join-Path $env:LOCALAPPDATA ('gil-msix-unsupported-' + [guid]::NewGuid().ToString('N'))
    New-Item -ItemType Directory -Path $env:CODEX_HOME | Out-Null
    try {
        $refused = (& $Alias install --no-wait 2>&1) -join "`n"
        if ($LASTEXITCODE -eq 0 -or $refused -notmatch 'outside the MSIX shared-directory exclusions') { throw 'Unsupported CODEX_HOME was not refused' }
        $global:LASTEXITCODE = 0
        Assert-Claude $false $true
        if (Test-Path (Join-Path $env:CODEX_HOME 'config.toml')) { throw 'Refused install wrote a config' }
    } finally { Remove-Item -LiteralPath $env:CODEX_HOME -Recurse -Force; Remove-Item Env:CODEX_HOME }
    $checks.Add('unsupported AppData CODEX_HOME refuses before edits')

    node "$PSScriptRoot/test-virtualization.mjs" $Alias $Version $fixture $projectEvidence
    if ($LASTEXITCODE -ne 0) {
        foreach ($path in @($bindings, $records)) {
            if (Test-Path -LiteralPath $path) {
                $acl = Get-Acl -LiteralPath $path
                Write-Host "Fixture ACL: $path owner=$($acl.Owner) protected=$($acl.AreAccessRulesProtected) sddl=$($acl.Sddl)"
                Get-ChildItem -LiteralPath $path -Force | Select-Object Name, Attributes | Out-String | Write-Host
            }
        }
        throw 'Installed virtualization isolation check failed'
    }
    $project = Get-Content -LiteralPath $projectEvidence -Raw | ConvertFrom-Json
    # Distinguish GIL unregister from OS app removal. External configs/records intentionally persist.
    $preserved = @($configs) + @($codexConfig, $project.binding) + @($project.projects.file)
    $hashes = @{}; foreach ($path in $preserved) { $hashes[$path] = (Get-FileHash $path).Hash }
    $privateCache = Join-Path $env:LOCALAPPDATA "Packages\$($Package.PackageFamilyName)\LocalCache"
    $privateFiles = @(Get-ChildItem -LiteralPath $privateCache -Recurse -File | Where-Object { $_.FullName -match 'msix-control-' })
    if ($privateFiles.Count -lt 2) { throw 'Negative control writes were not found in the package cache' }
    foreach ($file in $privateFiles) {
        if (([regex]::Matches([IO.File]::ReadAllText($file.FullName), 'helper started')).Count -ne 2) {
            throw 'Virtualized control did not preserve both process writes'
        }
    }
    Remove-AppxPackage -Package $Package.PackageFullName
    foreach ($path in $hashes.Keys) { if ((Get-FileHash $path).Hash -ne $hashes[$path]) { throw 'App removal deleted/changed shared data' } }
    foreach ($path in $privateFiles.FullName) { if (Test-Path -LiteralPath $path) { throw 'App removal retained virtualized control' } }
    $checks.Add('OS package removal preserves external data and removes virtualized controls')
    $os = Get-CimInstance Win32_OperatingSystem
    $notVerified = @('minimum Windows 11 build 22000 device', 'real Claude/Codex integration and Monitor UI', 'WACK', 'Store certification')
    if ($os.Caption -notmatch 'Windows 11') { $notVerified += 'Windows 11 client' }
    [ordered]@{
        source_commit = $env:GITHUB_SHA
        workflow_run = "https://github.com/$env:GITHUB_REPOSITORY/actions/runs/$env:GITHUB_RUN_ID"
        os = ($os | Select-Object Caption, Version, BuildNumber)
        runner_architecture = $env:RUNNER_ARCH
        package_architecture = 'x64'
        package_version = $Package.Version.ToString()
        claude_configuration_files = @($configs)
        checks = @($checks)
        virtualization = $project
        not_verified = $notVerified
    } | ConvertTo-Json -Depth 8 | Set-Content -LiteralPath $EvidencePath -Encoding utf8
    Write-Host 'PASS: real config preservation, unregister, selective virtualization, package removal persistence/cleanup'
} finally {
    # Preflight allowed only absent/empty directory trees; remove this disposable fixture data.
    foreach ($path in $owned) { if (Test-Path -LiteralPath $path) { Remove-Item -LiteralPath $path -Recurse -Force } }
}
