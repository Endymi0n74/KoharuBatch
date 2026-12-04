param(
    [string]$FolderName = 'v103',
    [string]$ButtonName = 'Sélectionner un dossier'
)

$ProofRoot = Split-Path -Parent $PSScriptRoot
if (-not (Test-Path -LiteralPath (Join-Path $ProofRoot 'PROOF.md'))) {
    throw "Proof root not found: $ProofRoot"
}

Add-Type -AssemblyName UIAutomationClient
Add-Type -AssemblyName UIAutomationTypes

$root = [System.Windows.Automation.AutomationElement]::RootElement
$windows = $root.FindAll(
    [System.Windows.Automation.TreeScope]::Children,
    [System.Windows.Automation.Condition]::TrueCondition
)

$chosen = $null
$item = $null
foreach ($window in $windows) {
    if ($window.Current.ControlType -ne [System.Windows.Automation.ControlType]::Window) { continue }
    $condition = New-Object System.Windows.Automation.PropertyCondition(
        [System.Windows.Automation.AutomationElement]::NameProperty,
        $FolderName
    )
    $candidate = $window.FindFirst(
        [System.Windows.Automation.TreeScope]::Descendants,
        $condition
    )
    if ($null -ne $candidate) {
        $chosen = $window
        $item = $candidate
        break
    }
}

if ($null -eq $chosen) { throw "Folder '$FolderName' not found in any native window" }
Write-Output "WINDOW=$($chosen.Current.Name) ITEM=$($item.Current.Name) TYPE=$($item.Current.ControlType.ProgrammaticName)"

try {
    $pattern = $item.GetCurrentPattern([System.Windows.Automation.SelectionItemPattern]::Pattern)
    $pattern.Select()
    Write-Output 'SELECTED=SelectionItem'
} catch {
    try {
        $pattern = $item.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern)
        $pattern.Invoke()
        Write-Output 'INVOKED=Invoke'
    } catch {
        Write-Output "ITEM_PATTERN_ERROR=$($_.Exception.Message)"
    }
}

Start-Sleep -Seconds 1

$buttonCondition = New-Object System.Windows.Automation.PropertyCondition(
    [System.Windows.Automation.AutomationElement]::NameProperty,
    $ButtonName
)
$button = $chosen.FindFirst(
    [System.Windows.Automation.TreeScope]::Descendants,
    $buttonCondition
)
if ($null -eq $button) {
    $buttons = $chosen.FindAll(
        [System.Windows.Automation.TreeScope]::Descendants,
        (New-Object System.Windows.Automation.PropertyCondition(
            [System.Windows.Automation.AutomationElement]::ControlTypeProperty,
            [System.Windows.Automation.ControlType]::Button
        ))
    )
    foreach ($candidate in $buttons) { Write-Output "BUTTON=$($candidate.Current.Name)" }
    throw "Native button '$ButtonName' not found"
}
$invoke = $button.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern)
$invoke.Invoke()
Write-Output "BUTTON_INVOKED=$($button.Current.Name)"
Start-Sleep -Seconds 1
