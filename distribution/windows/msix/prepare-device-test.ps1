# Maintainer CI only. Repackage the exact Store candidate, export only the public certificate.
# The private key is non-exportable and deleted even if signing or installation checks fail.
$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest
if (-not $IsWindows -or $env:VERSION -notmatch '^\d+\.\d+\.\d+$' -or
    $env:SOURCE_COMMIT -notmatch '^[a-f0-9]{40}$' -or $env:SOURCE_SHA256 -notmatch '^[a-f0-9]{64}$' -or
    $env:SOURCE_RUN_ID -notmatch '^\d+$') { throw 'Device testing requires Windows and pinned candidate inputs' }
$sourceCommit = $env:SOURCE_COMMIT
$sourceHash = $env:SOURCE_SHA256
$version = $env:VERSION
$inputPackage = 'target/original-candidate/gil-store-upload.msix'
$receipt = Get-Content 'target/original-candidate/build-info.json' -Raw | ConvertFrom-Json
if ($receipt.source_commit -ne $sourceCommit -or $receipt.package_version -ne "$version.0" -or
    $receipt.workflow_run -ne "https://github.com/$env:GITHUB_REPOSITORY/actions/runs/$env:SOURCE_RUN_ID" -or
    $receipt.msix_sha256 -ne $sourceHash -or (Get-FileHash $inputPackage -Algorithm SHA256).Hash -ne $sourceHash) {
    throw 'Original candidate provenance mismatch'
}
# Older receipts used the numeric package version for both CLI and MCP.
$coreVersion = if ($receipt.PSObject.Properties['core_version']) { $receipt.core_version } else { $version }
if (Get-AppxPackage -Name 'GIL.Dev') { throw 'Existing GIL.Dev package: use a disposable runner' }
$alias = Join-Path $env:LOCALAPPDATA 'Microsoft/WindowsApps/gil.exe'
if (Test-Path -LiteralPath $alias) { throw 'Existing GIL alias: use a disposable runner' }
$out = 'target/msix-device-test'
New-Item -ItemType Directory -Path $out -Force | Out-Null
Add-Type -AssemblyName System.IO.Compression.FileSystem
[System.IO.Compression.ZipFile]::ExtractToDirectory((Resolve-Path $inputPackage).Path, "$pwd/target/device-candidate")
$exe = 'target/device-candidate/gil.exe'
$start = 'target/device-candidate/gil-start.exe'
foreach ($pair in @(@($exe, $receipt.executable_sha256), @($start, $receipt.start_executable_sha256))) {
    if ((Get-FileHash $pair[0] -Algorithm SHA256).Hash -ne $pair[1]) { throw 'Candidate executable hash mismatch' }
}
[xml] $expected = Get-Content 'target/device-candidate/AppxManifest.xml' -Raw
$expected.Package.Identity.SetAttribute('Name', 'GIL.Dev')
$expected.Package.Identity.SetAttribute('Publisher', 'CN=GIL Dev')
$expected.SelectSingleNode('//*[local-name()="PublisherDisplayName"]').InnerText = 'GIL Dev'
$package = "$out/gil-device-test.msix"
$publicCert = "$out/gil-device-test.cer"
$cert = $null
try {
    & './candidate-source/distribution/windows/msix/build-msix.ps1' -Exe $exe -StartExe $start -Version $version `
        -IdentityName 'GIL.Dev' -Publisher 'CN=GIL Dev' -PublisherDisplayName 'GIL Dev' -Out $package
    if ($LASTEXITCODE -ne 0) { throw 'Development packaging failed' }
    [System.IO.Compression.ZipFile]::ExtractToDirectory((Resolve-Path $package).Path, "$pwd/target/device-manifest-check")
    [xml] $actual = Get-Content 'target/device-manifest-check/AppxManifest.xml' -Raw
    if ($actual.OuterXml -cne $expected.OuterXml) { throw 'Manifest differs beyond development identity and publisher display name' }
    foreach ($pair in @(@('gil.exe', $receipt.executable_sha256), @('gil-start.exe', $receipt.start_executable_sha256))) {
        if ((Get-FileHash "target/device-manifest-check/$($pair[0])" -Algorithm SHA256).Hash -ne $pair[1]) { throw 'Packaged executable hash mismatch' }
    }
    $cert = New-SelfSignedCertificate -Type Custom -Subject 'CN=GIL Dev' -KeyUsage DigitalSignature `
        -FriendlyName "GIL $version temporary device test" -CertStoreLocation Cert:\CurrentUser\My `
        -KeyExportPolicy NonExportable -NotAfter (Get-Date).AddDays(14) `
        -TextExtension @('2.5.29.37={text}1.3.6.1.5.5.7.3.3', '2.5.29.19={text}')
    Export-Certificate -Cert $cert -FilePath $publicCert | Out-Null
    $signtool = Get-ChildItem "${env:ProgramFiles(x86)}\Windows Kits\10\bin" -Recurse -Filter signtool.exe |
        Where-Object FullName -match '\\x64\\' | Sort-Object FullName | Select-Object -Last 1
    if (-not $signtool) { throw 'Windows SDK signtool missing' }
    & $signtool.FullName sign /fd SHA256 /s My /sha1 $cert.Thumbprint $package
    if ($LASTEXITCODE -ne 0) { throw 'Development signing failed' }
    Import-Certificate -FilePath $publicCert -CertStoreLocation Cert:\LocalMachine\TrustedPeople | Out-Null
    & $signtool.FullName verify /pa /v $package
    if ($LASTEXITCODE -ne 0) { throw 'Package signature verification failed' }
    Add-AppxPackage -Path $package
    $installed = Get-AppxPackage -Name 'GIL.Dev'
    if (-not $installed -or $installed.Version.ToString() -ne "$version.0") { throw 'Device package install verification failed' }
    node ./candidate-source/distribution/windows/msix/smoke.mjs $alias $coreVersion
    if ($LASTEXITCODE -ne 0) { throw 'Installed device package CLI/MCP smoke failed' }
    $info = [ordered]@{
        purpose = 'Temporary device test only; not Microsoft Store approved or signed'
        version = "$version.0"
        core_version = $coreVersion
        identity_name = 'GIL.Dev'
        publisher = 'CN=GIL Dev'
        source_commit = $sourceCommit
        original_store_msix_sha256 = $sourceHash
        executable_sha256 = $receipt.executable_sha256
        start_executable_sha256 = $receipt.start_executable_sha256
        device_msix_sha256 = (Get-FileHash $package -Algorithm SHA256).Hash.ToLowerInvariant()
        public_certificate_sha256 = (Get-FileHash $publicCert -Algorithm SHA256).Hash.ToLowerInvariant()
        certificate_thumbprint = $cert.Thumbprint
        certificate_expires_utc = $cert.NotAfter.ToUniversalTime().ToString('o')
        workflow_commit = $env:GITHUB_SHA
        workflow_run = "https://github.com/$env:GITHUB_REPOSITORY/actions/runs/$env:GITHUB_RUN_ID"
        verified = @('source artifact and executable hashes', 'manifest unchanged except development identity', 'package signature', 'installed CLI and MCP protocol/Monitor resource')
        not_verified = @('real Claude/Codex integration and Monitor UI', 'WACK', 'Store certification', 'Smart App Control enforcement; development-signed package may be blocked')
    }
    $info | ConvertTo-Json -Depth 4 | Set-Content "$out/test-package-info.json" -Encoding utf8
    @("$($info.device_msix_sha256)  gil-device-test.msix", "$($info.public_certificate_sha256)  gil-device-test.cer") |
        Set-Content "$out/checksums.txt" -Encoding utf8
} finally {
    Get-AppxPackage -Name 'GIL.Dev' | Remove-AppxPackage
    if ($cert) {
        Remove-Item "Cert:\LocalMachine\TrustedPeople\$($cert.Thumbprint)" -ErrorAction SilentlyContinue
        Remove-Item "Cert:\CurrentUser\My\$($cert.Thumbprint)" -DeleteKey -ErrorAction Stop
    }
}
