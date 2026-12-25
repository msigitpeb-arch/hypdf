# Waits until Hyper PDF is open again after an update, and fails if a setup window shows meanwhile.
param([Parameter(Mandatory)][datetime]$Since)
foreach ($try in 1..600) {
  $windows = @(Get-Process -ErrorAction SilentlyContinue | Where-Object MainWindowTitle)
  $setup = $windows | Where-Object MainWindowTitle -like '*Hyper PDF*Setup*'
  if ($setup) {
    Write-Output "A setup window showed: $($setup.MainWindowTitle)"
    exit 1
  }
  if ($windows | Where-Object { $_.Name -eq 'Hyper PDF' -and $_.StartTime -gt $Since }) {
    Write-Output "Window back after $([int]((Get-Date) - $Since).TotalSeconds) s, no setup window"
    exit 0
  }
  Start-Sleep -Milliseconds 100
}
Write-Output 'Hyper PDF did not open again'
exit 1
