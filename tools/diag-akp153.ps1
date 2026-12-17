# Read-only Windows PnP inventory for AJAZZ AKP153 and related HID devices.
# Run: powershell -NoProfile -ExecutionPolicy Bypass -File tools/diag-akp153.ps1
# No device is opened or written to. Share the log only after checking personal data.
$ErrorActionPreference = 'Stop'
$desktop = [Environment]::GetFolderPath('Desktop')
if (-not $desktop -or -not (Test-Path -LiteralPath $desktop)) { throw 'Desktop folder unavailable' }
$log = Join-Path $desktop ('novydeck-akp153-pnp-{0}.txt' -f (Get-Date -Format 'yyyyMMdd-HHmmss'))
$ids = @('VID_0300', 'VID_5548', 'VID_3142')
$matchesId = { param($id) $id -and (@($ids | Where-Object { $id.IndexOf($_, [StringComparison]::OrdinalIgnoreCase) -ge 0 }).Count -gt 0) }
$lines = [System.Collections.Generic.List[string]]::new()
$lines.Add('NovyDeck read-only AKP153 PnP inventory')
$lines.Add(('Time: {0:o}' -f (Get-Date)))
$lines.Add('Instance paths may contain personal data; review before sharing.')
$lines.Add('Get-PnpDevice:')
try {
    Get-PnpDevice | Where-Object { & $matchesId $_.InstanceId } | ForEach-Object {
        $lines.Add(('  Name={0} Status={1} Class={2} InstanceId={3}' -f $_.FriendlyName, $_.Status, $_.Class, $_.InstanceId))
        try {
            Get-PnpDeviceProperty -InstanceId $_.InstanceId -KeyName 'DEVPKEY_Device_DriverVersion','DEVPKEY_Device_DriverProvider','DEVPKEY_Device_Service' -ErrorAction Stop | ForEach-Object {
                $lines.Add(('    {0}={1}' -f $_.KeyName, $_.Data))
            }
        } catch { $lines.Add(('    Driver properties unavailable: {0}' -f $_.Exception.Message)) }
    }
} catch { $lines.Add(('  Get-PnpDevice unavailable: {0}' -f $_.Exception.Message)) }
$lines.Add('Win32_PnPEntity:')
try {
    Get-CimInstance Win32_PnPEntity | Where-Object { & $matchesId $_.PNPDeviceID } | ForEach-Object {
        $lines.Add(('  Name={0} Manufacturer={1} Service={2} Status={3} PNPDeviceID={4}' -f $_.Name, $_.Manufacturer, $_.Service, $_.Status, $_.PNPDeviceID))
    }
} catch { $lines.Add(('  Win32_PnPEntity unavailable: {0}' -f $_.Exception.Message)) }
[System.IO.File]::WriteAllLines($log, $lines, [System.Text.UTF8Encoding]::new($false))
Write-Output $log
