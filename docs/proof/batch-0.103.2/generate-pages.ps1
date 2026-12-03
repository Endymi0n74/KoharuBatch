# Generates the 20 synthetic pages used to measure koharu-batch 0.103.2.
# Not manga scans: drawn pages, with a growing amount of Japanese text, mixed
# page sizes, panels, colour and grayscale, and one blank page.
Add-Type -AssemblyName System.Drawing

$root = Split-Path -Parent $PSCommandPath
$pages = Join-Path $root 'pages'
New-Item -ItemType Directory -Force -Path $pages | Out-Null

$sentences = @(
  '今日はいい天気ですね。',
  'おはよう、元気にしてた？',
  'この街には秘密がある。',
  'ちょっと待って、今行くよ。',
  '彼女の名前はミナっていうんだ。',
  'そんなはずない！',
  '明日の朝、駅前で待ってる。',
  '雨が降りそうだな。',
  'その本、どこで見つけたの？',
  '静かに、誰か来る。',
  '二人で行けば大丈夫さ。',
  'あの日のことを覚えてる？',
  'もう戻れないのかもしれない。',
  '大丈夫、私がついてる。',
  '町の外れに古い屋敷がある。',
  '鍵は君が持っているはずだ。',
  '時間がない、急ごう。',
  '最後にもう一度だけ会いたい。',
  '夜明けまでここにいよう。',
  'ありがとう、また明日。'
)

function Wrap-Text([string]$text, [int]$perLine) {
  $lines = @()
  for ($i = 0; $i -lt $text.Length; $i += $perLine) {
    $len = [Math]::Min($perLine, $text.Length - $i)
    $lines += $text.Substring($i, $len)
  }
  return $lines
}

# width, height, panels, texts, colour, extension
$specs = @(
  @(1200, 1700, 2, 2, $false, 'png'),
  @(1200, 1700, 3, 3, $false, 'jpg'),
  @(1000, 1500, 4, 4, $true,  'png'),
  @(1400, 2000, 4, 5, $false, 'png'),
  @(900,  1300, 2, 3, $true,  'jpg'),
  @(1600, 1200, 5, 8, $false, 'png'),
  @(1200, 1700, 0, 0, $false, 'png'),
  @(1200, 1700, 6, 10, $false, 'png'),
  @(1400, 2000, 6, 12, $true,  'jpg'),
  @(1200, 1700, 6, 7, $false, 'png'),
  @(1300, 1800, 5, 9, $true,  'png'),
  @(1500, 2100, 6, 14, $false, 'png'),
  @(1100, 1600, 4, 6, $true,  'jpg'),
  @(1600, 2200, 7, 16, $false, 'png'),
  @(1200, 1700, 3, 1, $false, 'png'),
  @(1400, 1900, 6, 13, $true,  'png'),
  @(1200, 1700, 5, 11, $false, 'jpg'),
  @(1500, 2000, 7, 17, $false, 'png'),
  @(1300, 1700, 5, 15, $true,  'png'),
  @(1600, 2400, 8, 20, $false, 'png')
)

for ($p = 0; $p -lt $specs.Count; $p++) {
  $w, $h, $panels, $texts, $colour, $ext = $specs[$p]
  $bmp = New-Object System.Drawing.Bitmap($w, $h)
  $g = [System.Drawing.Graphics]::FromImage($bmp)
  $g.SmoothingMode = [System.Drawing.Drawing2D.SmoothingMode]::AntiAlias
  $g.TextRenderingHint = [System.Drawing.Text.TextRenderingHint]::AntiAliasGridFit
  if ($colour) {
    $g.Clear([System.Drawing.Color]::FromArgb(255, 248, 240, 228))
  } else {
    $g.Clear([System.Drawing.Color]::White)
  }
  $border = New-Object System.Drawing.Pen([System.Drawing.Color]::Black, 3)
  $thin = New-Object System.Drawing.Pen([System.Drawing.Color]::Black, 2)
  $black = [System.Drawing.Brushes]::Black

  $margin = [int]($w * 0.05)
  $usableH = $h - 2 * $margin
  if ($panels -gt 0) {
    $rowH = [int]($usableH / $panels)
    for ($i = 0; $i -lt $panels; $i++) {
      $top = $margin + $i * $rowH
      $rect = [System.Drawing.Rectangle]::new($margin, $top, $w - 2 * $margin, $rowH - 12)
      $g.DrawRectangle($border, $rect)
    }
  }

  if ($texts -gt 0) {
    $cols = if ($w -gt $h) { 3 } else { 2 }
    $rows = [Math]::Max(1, [Math]::Ceiling($texts / $cols))
    $cellW = [int](($w - 2 * $margin) / $cols)
    $cellH = [int]($usableH / $rows)
    $fontSize = [Math]::Max(12, [int]([Math]::Min($cellW / 14, $cellH / 10)))
    $font = New-Object System.Drawing.Font('Yu Gothic', $fontSize, [System.Drawing.FontStyle]::Regular)
    $format = New-Object System.Drawing.StringFormat
    $format.Alignment = [System.Drawing.StringAlignment]::Center
    $format.LineAlignment = [System.Drawing.StringAlignment]::Center
    for ($t = 0; $t -lt $texts; $t++) {
      $col = $t % $cols
      $row = [Math]::Floor($t / $cols)
      $bw = [int]($cellW * 0.84)
      $bh = [int]($cellH * 0.62)
      $x = $margin + $col * $cellW + [int](($cellW - $bw) / 2)
      $y = $margin + $row * $cellH + [int](($cellH - $bh) / 2)
      $g.FillEllipse([System.Drawing.Brushes]::White, $x, $y, $bw, $bh)
      $g.DrawEllipse($thin, $x, $y, $bw, $bh)
      $sentence = $sentences[($p * 3 + $t) % $sentences.Count]
      $perLine = [Math]::Max(3, [int](($bw - 24) / ($fontSize * 1.05)))
      $lines = Wrap-Text $sentence $perLine
      $box = [System.Drawing.RectangleF]::new($x + 12, $y + 10, $bw - 24, $bh - 20)
      $g.DrawString(($lines -join "`n"), $font, $black, $box, $format)
    }
    $format.Dispose()
    $font.Dispose()
  }

  $name = 'p{0:D2}' -f ($p + 1)
  $path = Join-Path $pages "$name.$ext"
  if ($ext -eq 'jpg') {
    $bmp.Save($path, [System.Drawing.Imaging.ImageFormat]::Jpeg)
  } else {
    $bmp.Save($path, [System.Drawing.Imaging.ImageFormat]::Png)
  }
  $border.Dispose()
  $thin.Dispose()
  $g.Dispose()
  $bmp.Dispose()
  "{0}: {1}x{2}, {3} panels, {4} texts" -f "$name.$ext", $w, $h, $panels, $texts
}
