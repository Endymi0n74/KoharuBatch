# Inspects or drives the native folder picker that rfd opens for the batch
# dialog. The picker's folder field is not exposed through UI Automation here,
# so this uses window messages on the dialog's own controls: it sets the edit
# text and presses the picker's button. No synthetic mouse or keyboard input.
# Usage:
#   powershell -File native-folder-dialog.ps1 -Mode inspect [-TitleMatch Save]
#   powershell -File native-folder-dialog.ps1 -Mode choose -Path D:\some\folder
#   powershell -File native-folder-dialog.ps1 -Mode cancel
param(
  [string]$Mode = "inspect",
  [string]$Path = "",
  [string]$TitleMatch = ""
)

$ErrorActionPreference = "Stop"
[Console]::OutputEncoding = [Text.Encoding]::UTF8

Add-Type @"
using System;
using System.Text;
using System.Collections.Generic;
using System.Runtime.InteropServices;

public class Picker {
  public delegate bool EnumProc(IntPtr handle, IntPtr state);
  [DllImport("user32.dll")] public static extern bool EnumWindows(EnumProc callback, IntPtr state);
  [DllImport("user32.dll")] public static extern bool EnumChildWindows(IntPtr parent, EnumProc callback, IntPtr state);
  [DllImport("user32.dll")] public static extern int GetWindowThreadProcessId(IntPtr handle, out int pid);
  [DllImport("user32.dll", CharSet=CharSet.Unicode)] public static extern int GetClassName(IntPtr handle, StringBuilder text, int size);
  [DllImport("user32.dll", CharSet=CharSet.Unicode)] public static extern int GetWindowText(IntPtr handle, StringBuilder text, int size);
  [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr handle);
  [DllImport("user32.dll")] public static extern int GetDlgCtrlID(IntPtr handle);
  [DllImport("user32.dll", CharSet=CharSet.Unicode)] public static extern IntPtr SendMessage(IntPtr handle, uint message, IntPtr wparam, string lparam);
  [DllImport("user32.dll")] public static extern IntPtr SendMessage(IntPtr handle, uint message, IntPtr wparam, IntPtr lparam);

  public static List<IntPtr> Dialogs(int[] pids) {
    var found = new List<IntPtr>();
    EnumWindows((handle, state) => {
      int pid;
      GetWindowThreadProcessId(handle, out pid);
      if (Array.IndexOf(pids, pid) >= 0 && IsWindowVisible(handle)) {
        var name = new StringBuilder(256);
        GetClassName(handle, name, 256);
        if (name.ToString() == "#32770") found.Add(handle);
      }
      return true;
    }, IntPtr.Zero);
    return found;
  }

  public static List<IntPtr> Children(IntPtr parent) {
    var found = new List<IntPtr>();
    EnumChildWindows(parent, (handle, state) => { found.Add(handle); return true; }, IntPtr.Zero);
    return found;
  }

  public static string ClassOf(IntPtr handle) {
    var name = new StringBuilder(256);
    GetClassName(handle, name, 256);
    return name.ToString();
  }

  public static string TextOf(IntPtr handle) {
    var name = new StringBuilder(512);
    GetWindowText(handle, name, 512);
    return name.ToString();
  }

  public static void SetText(IntPtr handle, string text) {
    SendMessage(handle, 0x000C, IntPtr.Zero, text);
  }

  public static void Click(IntPtr handle) {
    SendMessage(handle, 0x00F5, IntPtr.Zero, IntPtr.Zero);
  }
}
"@

$pids = @((Get-Process koharu -ErrorAction SilentlyContinue).Id)
$dialogs = [Picker]::Dialogs($pids)
if ($dialogs.Count -eq 0) {
  "NO_DIALOG"
  exit 1
}

$target = $null
foreach ($handle in $dialogs) {
  $title = [Picker]::TextOf($handle)
  if ($TitleMatch -eq "" -or $title.Contains($TitleMatch)) { $target = $handle }
}
if (-not $target) { $target = $dialogs[$dialogs.Count - 1] }

"DIALOG title='$([Picker]::TextOf($target))' count=$($dialogs.Count)"
$children = [Picker]::Children($target)

if ($Mode -eq "inspect") {
  foreach ($handle in $children) {
    $class = [Picker]::ClassOf($handle)
    $text = [Picker]::TextOf($handle)
    $id = [Picker]::GetDlgCtrlID($handle)
    if ($class -ne "Static" -or $text) { "class='$class' id=$id text='$text'" }
  }
  exit 0
}

if ($Mode -eq "cancel") {
  $cancel = $children | Where-Object { [Picker]::GetDlgCtrlID($_) -eq 2 } | Select-Object -First 1
  if (-not $cancel) { "NO_CANCEL"; exit 1 }
  [Picker]::Click($cancel)
  "CANCELED"
  exit 0
}

# The folder field is the edit with control id 1152; the confirm button carries id 1.
$edit = $children | Where-Object { [Picker]::ClassOf($_) -eq "Edit" -and [Picker]::GetDlgCtrlID($_) -eq 1152 } | Select-Object -First 1
if (-not $edit) { $edit = $children | Where-Object { [Picker]::ClassOf($_) -eq "Edit" } | Select-Object -First 1 }
if (-not $edit) { "NO_EDIT"; exit 1 }
[Picker]::SetText($edit, $Path)
Start-Sleep -Milliseconds 300
"SET_PATH=$Path -> '$([Picker]::TextOf($edit))'"

$confirm = $children | Where-Object { [Picker]::GetDlgCtrlID($_) -eq 1 } | Select-Object -First 1
if (-not $confirm) { "NO_CONFIRM"; exit 1 }
[Picker]::Click($confirm)
"CLICKED='$([Picker]::TextOf($confirm))'"
