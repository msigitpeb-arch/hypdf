# Waits for the button of Hyper PDF with the given name, or else one containing it, and presses it.
param([Parameter(Mandatory)][string]$Wanted)
Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
$automation = [Windows.Automation.AutomationElement]
$isButton = New-Object Windows.Automation.PropertyCondition(
  $automation::ControlTypeProperty, [Windows.Automation.ControlType]::Button)
$names = @()
foreach ($try in 1..60) {
  $app = Get-Process 'Hyper PDF' -ErrorAction SilentlyContinue | Where-Object MainWindowHandle | Select-Object -First 1
  if ($app) {
    $buttons = @($automation::FromHandle($app.MainWindowHandle).FindAll('Descendants', $isButton))
    $exact = @($buttons | Where-Object { $_.Current.Name -eq $Wanted })
    $partial = @($buttons | Where-Object { $_.Current.Name -like "*$Wanted*" })
    $button = $exact + $partial | Select-Object -First 1
    if ($button) {
      $button.GetCurrentPattern([Windows.Automation.InvokePattern]::Pattern).Invoke()
      Write-Output "Pressed $Wanted"
      exit 0
    }
    $names = $buttons | ForEach-Object { $_.Current.Name }
  }
  Start-Sleep -Seconds 1
}
Write-Output "No button $Wanted among: $($names -join ' / ')"
exit 1
