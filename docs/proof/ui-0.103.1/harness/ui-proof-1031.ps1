param(
    [Parameter(Mandatory = $true)][ValidateSet('click-app', 'capture-app', 'capture-dialog', 'type-only', 'type-folder', 'click-native', 'list')][string]$Action,
    [int]$X = 0,
    [int]$Y = 0,
    [string]$Path = '',
    [string]$Folder = ''
)

$ProofRoot = Split-Path -Parent $PSScriptRoot
if (-not (Test-Path -LiteralPath (Join-Path $ProofRoot 'PROOF.md'))) {
    throw "Proof root not found: $ProofRoot"
}

Add-Type -AssemblyName System.Drawing
Add-Type @"
using System;
using System.Text;
using System.Runtime.InteropServices;

public static class UiProof {
    public delegate bool EnumProc(IntPtr hWnd, IntPtr lParam);
    [StructLayout(LayoutKind.Sequential)] public struct RECT { public int Left, Top, Right, Bottom; }
    [StructLayout(LayoutKind.Sequential)] public struct KEYBDINPUT { public ushort wVk; public ushort wScan; public uint dwFlags; public uint time; public IntPtr dwExtraInfo; }
    [StructLayout(LayoutKind.Sequential)] public struct INPUT { public uint type; public KEYBDINPUT ki; }

    [DllImport("user32.dll")] public static extern bool PostMessage(IntPtr hWnd, uint msg, IntPtr wParam, IntPtr lParam);
    [DllImport("user32.dll")] public static extern IntPtr SendMessage(IntPtr hWnd, uint msg, IntPtr wParam, IntPtr lParam);
    [DllImport("user32.dll")] public static extern IntPtr GetDlgItem(IntPtr hDlg, int id);
    [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr hWnd, out RECT rect);
    [DllImport("user32.dll")] public static extern bool PrintWindow(IntPtr hWnd, IntPtr hdc, uint flags);
    [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr hWnd);
    [DllImport("user32.dll")] public static extern int GetWindowText(IntPtr hWnd, StringBuilder text, int max);
    [DllImport("user32.dll")] public static extern int GetClassName(IntPtr hWnd, StringBuilder text, int max);
    [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr hWnd, out uint pid);
    [DllImport("kernel32.dll")] public static extern uint GetCurrentThreadId();
    [DllImport("user32.dll")] public static extern bool AttachThreadInput(uint idAttach, uint idAttachTo, bool attach);
    [DllImport("user32.dll")] public static extern IntPtr SetFocus(IntPtr hWnd);
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr hWnd);
    [DllImport("user32.dll")] public static extern bool EnumWindows(EnumProc callback, IntPtr lParam);
    [DllImport("user32.dll")] public static extern uint SendInput(uint count, INPUT[] inputs, int size);

    public static IntPtr FindDialog(uint pid, string title) {
        IntPtr found = IntPtr.Zero;
        EnumWindows(delegate(IntPtr hWnd, IntPtr lParam) {
            uint owner; GetWindowThreadProcessId(hWnd, out owner);
            if (owner != pid || !IsWindowVisible(hWnd)) return true;
            var cls = new StringBuilder(128); GetClassName(hWnd, cls, 128);
            if (cls.ToString() != "#32770") return true;
            var text = new StringBuilder(512); GetWindowText(hWnd, text, 512);
            if (title.Length > 0 && !text.ToString().Contains(title)) return true;
            found = hWnd; return false;
        }, IntPtr.Zero);
        return found;
    }

    public static void Focus(IntPtr hWnd) {
        uint owner; GetWindowThreadProcessId(hWnd, out owner);
        uint current = GetCurrentThreadId();
        AttachThreadInput(current, owner, true);
        SetForegroundWindow(hWnd);
        SetFocus(hWnd);
        AttachThreadInput(current, owner, false);
    }

    static INPUT Key(ushort vk, ushort scan, uint flags, bool down) {
        var input = new INPUT();
        input.type = 1;
        input.ki.wVk = vk;
        input.ki.wScan = scan;
        input.ki.dwFlags = flags | (down ? 0u : 2u);
        input.ki.time = 0;
        input.ki.dwExtraInfo = IntPtr.Zero;
        return input;
    }

    public static void CtrlA() {
        var inputs = new INPUT[] {
            Key(0x11, 0, 0, true), Key(0x41, 0, 0, true),
            Key(0x41, 0, 0, false), Key(0x11, 0, 0, false)
        };
        SendInput((uint)inputs.Length, inputs, Marshal.SizeOf(typeof(INPUT)));
    }

    public static void Enter() {
        var inputs = new INPUT[] { Key(0x0D, 0, 0, true), Key(0x0D, 0, 0, false) };
        SendInput((uint)inputs.Length, inputs, Marshal.SizeOf(typeof(INPUT)));
    }

    public static void Type(string text) {
        foreach (char c in text) {
            var inputs = new INPUT[] { Key(0, c, 4, true), Key(0, c, 4, false) };
            SendInput((uint)inputs.Length, inputs, Marshal.SizeOf(typeof(INPUT)));
        }
    }
}
"@

$app = Get-Process koharu -ErrorAction Stop |
    Where-Object { $_.MainWindowHandle -ne 0 } |
    Select-Object -First 1
if ($null -eq $app) { throw 'KoharuBatch window not found' }
$hwnd = [IntPtr]$app.MainWindowHandle

function Resolve-ProofPath([string]$name) {
    if ([string]::IsNullOrWhiteSpace($name)) { throw 'A proof capture path is required' }
    if ([IO.Path]::IsPathRooted($name)) { return $name }
    return Join-Path $ProofRoot $name
}

function Save-Window([IntPtr]$window, [string]$file) {
    $rect = New-Object UiProof+RECT
    [UiProof]::GetWindowRect($window, [ref]$rect) | Out-Null
    $width = $rect.Right - $rect.Left
    $height = $rect.Bottom - $rect.Top
    $bitmap = New-Object System.Drawing.Bitmap $width, $height
    $graphics = [System.Drawing.Graphics]::FromImage($bitmap)
    $hdc = $graphics.GetHdc()
    $ok = [UiProof]::PrintWindow($window, $hdc, 2)
    $graphics.ReleaseHdc($hdc)
    $graphics.Dispose()
    $bitmap.Save($file, [System.Drawing.Imaging.ImageFormat]::Png)
    $bitmap.Dispose()
    Write-Output "PRINTWINDOW=$ok PATH=$file SIZE=${width}x${height}"
}

if ($Action -in @('capture-app', 'capture-dialog')) {
    if ([string]::IsNullOrWhiteSpace($Path)) { $Path = 'capture.png' }
    $Path = Resolve-ProofPath $Path
}

switch ($Action) {
    'click-app' {
        $lparam = (($Y -band 0xFFFF) -shl 16) -bor ($X -band 0xFFFF)
        [UiProof]::PostMessage($hwnd, 0x0201, [IntPtr]1, [IntPtr]$lparam) | Out-Null
        [UiProof]::PostMessage($hwnd, 0x0202, [IntPtr]0, [IntPtr]$lparam) | Out-Null
        Start-Sleep -Milliseconds 800
        Write-Output "CLICK=$X,$Y PID=$($app.Id) HANDLE=$($app.MainWindowHandle)"
    }
    'capture-app' {
        Save-Window $hwnd $Path
    }
    'capture-dialog' {
        $dialog = [UiProof]::FindDialog([uint32]$app.Id, '')
        if ($dialog -eq [IntPtr]::Zero) { throw 'Native dialog not found' }
        Save-Window $dialog $Path
    }
    'type-only' {
        $dialog = [UiProof]::FindDialog([uint32]$app.Id, '')
        if ($dialog -eq [IntPtr]::Zero) { throw 'Native dialog not found' }
        $edit = [UiProof]::GetDlgItem($dialog, 1152)
        [UiProof]::Focus($edit)
        [UiProof]::CtrlA()
        [UiProof]::Type($Folder)
        Start-Sleep -Milliseconds 500
        $text = New-Object System.Text.StringBuilder 512
        [UiProof]::GetWindowText($edit, $text, 512) | Out-Null
        Write-Output "DIALOG=$dialog EDIT=$edit TEXT=$($text.ToString())"
    }
    'type-folder' {
        $dialog = [UiProof]::FindDialog([uint32]$app.Id, '')
        if ($dialog -eq [IntPtr]::Zero) { throw 'Native dialog not found' }
        $edit = [UiProof]::GetDlgItem($dialog, 1152)
        $button = [UiProof]::GetDlgItem($dialog, 1)
        if ($edit -eq [IntPtr]::Zero) { throw 'Folder edit not found' }
        [UiProof]::Focus($edit)
        [UiProof]::CtrlA()
        [UiProof]::Type($Folder)
        Start-Sleep -Milliseconds 500
        [UiProof]::Enter()
        Start-Sleep -Seconds 1
        $after = [UiProof]::FindDialog([uint32]$app.Id, '')
        if ($after -ne [IntPtr]::Zero) {
            [UiProof]::SendMessage($button, 0x00F5, [IntPtr]::Zero, [IntPtr]::Zero) | Out-Null
            Start-Sleep -Milliseconds 800
        }
        Write-Output "TYPED=$Folder DIALOG=$dialog EDIT=$edit BUTTON=$button"
    }
    'click-native' {
        $dialog = [UiProof]::FindDialog([uint32]$app.Id, '')
        if ($dialog -eq [IntPtr]::Zero) { throw 'Native dialog not found' }
        $button = [UiProof]::GetDlgItem($dialog, 1)
        [UiProof]::SendMessage($button, 0x00F5, [IntPtr]::Zero, [IntPtr]::Zero) | Out-Null
        Start-Sleep -Milliseconds 800
        Write-Output "CLICKED_NATIVE DIALOG=$dialog BUTTON=$button"
    }
    'list' {
        $dialog = [UiProof]::FindDialog([uint32]$app.Id, '')
        if ($dialog -eq [IntPtr]::Zero) { Write-Output 'NO_DIALOG' } else { Write-Output "DIALOG=$dialog" }
    }
}
