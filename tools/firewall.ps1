$exe = [IO.Path]::GetFullPath((Join-Path $PSScriptRoot "..\target\release\new-burvy-dev.exe"))
$cloudflare = (Invoke-RestMethod "https://www.cloudflare.com/ips-v4") -split "\s+" | Where-Object { $_ }

$rule = @{
    DisplayName   = "burvy-dev"
    Direction     = "Inbound"
    Action        = "Allow"
    Protocol      = "TCP"
    LocalPort     = 3000
    RemoteAddress = $cloudflare
    Program       = $exe
}

Remove-NetFirewallRule -DisplayName "burvy-dev" -ErrorAction SilentlyContinue
New-NetFirewallRule @rule
