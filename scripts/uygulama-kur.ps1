# K-454: imzası ve envanteri doğrulanan Zee uygulama paketini yeni bir klasöre kurar.
#   powershell -File scripts\uygulama-kur.ps1 -Paket X.zip -Imzacilar allowed_signers -Imzaci KİMLİK -Hedef YENİ_KLASÖR
# allowed_signers paketten değil, yayıncının ayrı kanalından alınır.
param(
    [Parameter(Mandatory = $true)][string]$Paket,
    [Parameter(Mandatory = $true)][string]$Imzacilar,
    [Parameter(Mandatory = $true)][string]$Imzaci,
    [Parameter(Mandatory = $true)][string]$Hedef
)
$ErrorActionPreference = "Stop"
$utf8 = New-Object Text.UTF8Encoding($false)

function Ozet([string]$Yol) { (Get-FileHash -Algorithm SHA256 -LiteralPath $Yol).Hash.ToLower() }

# PowerShell borusu ikili veriyi bozar; arşiv baytları sürece doğrudan verilir.
function Imza-Dogrula([string]$Arsiv, [string]$Imza) {
    foreach ($deger in @($Imzacilar, $Imzaci, $Imza)) {
        if ($deger.Contains('"') -or $deger.EndsWith('\')) { throw "Yol ya da imzacı kimliği geçersiz." }
    }
    try { [Console]::InputEncoding = $utf8 } catch { }
    $bilgi = New-Object Diagnostics.ProcessStartInfo
    $bilgi.FileName = "ssh-keygen"
    $bilgi.Arguments = "-Y verify -f `"$Imzacilar`" -I `"$Imzaci`" -n zee-uygulama-paketi -s `"$Imza`""
    $bilgi.UseShellExecute = $false
    $bilgi.RedirectStandardInput = $true
    $bilgi.RedirectStandardOutput = $true
    $surec = [Diagnostics.Process]::Start($bilgi)
    $akis = [IO.File]::OpenRead($Arsiv)
    try { $akis.CopyTo($surec.StandardInput.BaseStream) } catch [IO.IOException] { } finally { $akis.Dispose() }
    try { $surec.StandardInput.Close() } catch [IO.IOException] { }
    [void]$surec.StandardOutput.ReadToEnd()
    $surec.WaitForExit()
    return $surec.ExitCode -eq 0
}

foreach ($dosya in @($Paket, "$Paket.sig", $Imzacilar)) {
    if (-not (Test-Path -LiteralPath $dosya -PathType Leaf)) { throw "Dosya yok: $dosya" }
}
$Imzacilar = (Resolve-Path -LiteralPath $Imzacilar).ProviderPath
$Hedef = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($Hedef)
if (Test-Path -LiteralPath $Hedef) { throw "$Hedef zaten var; üzerine kurulmaz." }
$ust = [IO.Path]::GetDirectoryName($Hedef)
[void][IO.Directory]::CreateDirectory($ust)
$gecici = [IO.Path]::Combine($ust, ".zee-paket-" + [Guid]::NewGuid().ToString("N"))
[void][IO.Directory]::CreateDirectory($gecici)
try {
    # İmza ve açma aynı özel kopya üzerindedir; denetimden sonra dosya değiştirilemez.
    $arsiv = [IO.Path]::Combine($gecici, "paket.zip")
    $imza = [IO.Path]::Combine($gecici, "imza")
    Copy-Item -LiteralPath $Paket -Destination $arsiv
    Copy-Item -LiteralPath "$Paket.sig" -Destination $imza
    if (-not (Imza-Dogrula $arsiv $imza)) { throw "RET: paket imzası bu imzacıyla doğrulanmadı." }
    Add-Type -AssemblyName System.IO.Compression.FileSystem
    $okuyucu = [IO.Compression.ZipFile]::OpenRead($arsiv)
    try {
        foreach ($girdi in $okuyucu.Entries) {
            if ($girdi.FullName -match '(^|/)\.\.(/|$)|^/|[\\:]') { throw "RET: paket yolu güvensiz." }
        }
    } finally { $okuyucu.Dispose() }
    $acik = [IO.Path]::Combine($gecici, "acik")
    [IO.Compression.ZipFile]::ExtractToDirectory($arsiv, $acik)
    $kokler = @(Get-ChildItem -LiteralPath $acik -Force)
    if ($kokler.Count -ne 1 -or -not $kokler[0].PSIsContainer) { throw "RET: paket düzeni geçersiz." }
    $kok = $kokler[0].FullName
    $satirlar = [IO.File]::ReadAllLines([IO.Path]::Combine($kok, "ENVANTER.tsv"), $utf8)
    if ($satirlar[0] -cne "# zee-uygulama-paketi-1") { throw "RET: envanter şeması bilinmiyor." }
    $kayitlar = @()
    foreach ($satir in $satirlar) {
        if ($satir -eq "" -or $satir.StartsWith("#")) { continue }
        $alan = $satir -split "`t"
        $yol = [IO.Path]::Combine($kok, $alan[0])
        if (-not (Test-Path -LiteralPath $yol -PathType Leaf) -or
            (Get-Item -LiteralPath $yol -Force).Length -ne [long]$alan[1] -or (Ozet $yol) -cne $alan[2]) {
            throw "RET: envanterle uyuşmayan dosya: $($alan[0])"
        }
        $kayitlar += "$($alan[0])`t$($alan[2])"
    }
    if (@(Get-ChildItem -LiteralPath $kok -Recurse -Force -File).Count -ne $kayitlar.Count + 1) {
        throw "RET: pakette envanter dışı dosya var."
    }
    $baslat = "Set-Location -LiteralPath (Join-Path `$PSScriptRoot 'uygulama')`r`n" +
        "& (Join-Path `$PSScriptRoot 'calisma-zamani/dil.exe') calistir . @args`r`nexit `$LASTEXITCODE`r`n"
    [IO.File]::WriteAllText([IO.Path]::Combine($kok, "baslat.ps1"), $baslat, $utf8)
    $kurulum = @("# zee-uygulama-kurulumu-1", $satirlar[1], "# imzaci=$Imzaci paket_sha256=$(Ozet $arsiv)") + $kayitlar
    foreach ($ek in @("ENVANTER.tsv", "baslat.ps1")) { $kurulum += "$ek`t$(Ozet ([IO.Path]::Combine($kok, $ek)))" }
    [IO.File]::WriteAllText([IO.Path]::Combine($kok, "KURULUM.tsv"), ($kurulum -join "`n") + "`n", $utf8)
    [IO.Directory]::Move($kok, $Hedef)
    Write-Output "Kuruldu: $($kayitlar.Count) paket dosyası. Başlat: $([IO.Path]::Combine($Hedef, 'baslat.ps1'))"
} finally {
    Remove-Item -LiteralPath $gecici -Recurse -Force
}
