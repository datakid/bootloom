$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
[Console]::OutputEncoding = [System.Text.UTF8Encoding]::new($false)
$rows = @(foreach ($d in (Get-Disk)) {
    $parts = @(if ($d.NumberOfPartitions -gt 0) {
        foreach ($p in (Get-Partition -DiskNumber $d.Number)) {
            [pscustomobject]@{
                name = "Partition $($p.PartitionNumber)"
                type = 'part'
                size = [uint64]$p.Size
                ro = [bool]$p.IsReadOnly
                mountpoints = @($p.AccessPaths | Where-Object { $_ -match '^[A-Za-z]:' })
            }
        }
    })
    [pscustomobject]@{
        name = "Disk $($d.Number)"
        type = 'disk'
        size = [uint64]$d.Size
        model = [string]$d.FriendlyName
        tran = [string]$d.BusType
        ro = [bool]$d.IsReadOnly
        mountpoints = @(if ($d.IsSystem -or $d.IsBoot) { '[SYSTEM]' })
        children = $parts
    }
})
ConvertTo-Json -InputObject @{blockdevices=$rows} -Depth 8 -Compress
