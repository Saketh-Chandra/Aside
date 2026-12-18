param(
    [Parameter(Mandatory = $true)]
    [ValidateSet('add', 'remove')]
    [string]$Action,
    [Parameter(Mandatory = $true)]
    [string]$Directory
)

$current = [Environment]::GetEnvironmentVariable('Path', 'User')
if ([string]::IsNullOrEmpty($current)) {
    $current = ''
}

$normalized = $Directory.TrimEnd('\')
$parts = New-Object System.Collections.Generic.List[string]
foreach ($part in ($current -split ';')) {
    if ([string]::IsNullOrWhiteSpace($part)) {
        continue
    }
    if ($part.TrimEnd('\') -ieq $normalized) {
        continue
    }
    $parts.Add($part)
}

if ($Action -eq 'add') {
    $parts.Add($Directory)
}

$next = ($parts -join ';')
[Environment]::SetEnvironmentVariable('Path', $next, 'User')
