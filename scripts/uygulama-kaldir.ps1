# K-454: yalnız kurulum kaydındaki, özeti değişmemiş dosyaları siler. Uygulamanın
# sonradan oluşturduğu dosyalar kalır ve listelenir.
#   powershell -File scripts\uygulama-kaldir.ps1 -Hedef KLASÖR [-Kayit SİLİNENLER.tsv]
param(
    [Parameter(Mandatory = $true)][string]$Hedef,
    [string]$Kayit = ""
)
$ErrorActionPreference = "Stop"
$utf8 = New-Object Text.UTF8Encoding($false)
$Hedef = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($Hedef)
$kurulum = [IO.Path]::Combine($Hedef, "KURULUM.tsv")
if (-not (Test-Path -LiteralPath $kurulum -PathType Leaf)) { throw "Kurulum kaydı yok: $kurulum" }
if ($Kayit) {
    $Kayit = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($Kayit)
    if (Test-Path -LiteralPath $Kayit) { throw "$Kayit zaten var; üzerine yazılmaz." }
}
$satirlar = [IO.File]::ReadAllLines($kurulum, $utf8)
if ($satirlar[0] -cne "# zee-uygulama-kurulumu-1") { throw "Kurulum kaydı şeması bilinmiyor." }
# Önce bütün dosyalar denetlenir; biri değişmişse hiçbiri silinmez.
$silinecek = @()
foreach ($satir in $satirlar) {
    if ($satir -eq "" -or $satir.StartsWith("#")) { continue }
    $alan = $satir -split "`t"
    if ($alan[0] -match '(^|/)\.\.(/|$)|^/|[\\:]') { throw "Kurulum kaydı yolu güvensiz." }
    $yol = [IO.Path]::Combine($Hedef, $alan[0])
    if (-not (Test-Path -LiteralPath $yol)) { continue }
    if (-not (Test-Path -LiteralPath $yol -PathType Leaf) -or
        (Get-FileHash -Algorithm SHA256 -LiteralPath $yol).Hash.ToLower() -cne $alan[1]) {
        throw "$($alan[0]) kurulumdan sonra değişmiş; hiçbir dosya silinmedi."
    }
    $silinecek += , @($yol, $satir)
}
$silinen = @()
foreach ($oge in $silinecek) {
    Remove-Item -LiteralPath $oge[0] -Force
    $silinen += $oge[1]
}
Remove-Item -LiteralPath $kurulum -Force
$silinen += "KURULUM.tsv`t-"
$klasorler = @(Get-ChildItem -LiteralPath $Hedef -Recurse -Force -Directory | Sort-Object { $_.FullName.Length } -Descending | ForEach-Object { $_.FullName })
foreach ($klasor in $klasorler + $Hedef) {
    if (@(Get-ChildItem -LiteralPath $klasor -Force).Count -eq 0) { [IO.Directory]::Delete($klasor) }
}
if ($Kayit) { [IO.File]::WriteAllText($Kayit, ($silinen -join "`n") + "`n", $utf8) }
Write-Output "Kaldırıldı: $($silinen.Count) dosya."
if (Test-Path -LiteralPath $Hedef) {
    Write-Output "Uygulamanın oluşturduğu dosyalar bırakıldı:"
    Get-ChildItem -LiteralPath $Hedef -Recurse -Force -File | ForEach-Object { $_.FullName }
}
