# K-453 (RFC-0049): Windows Kimlik Bilgisi Yöneticisi'ndeki tek genel kaydı okur
# ve yalnız başlatılan programın ortamına verir. Değer yazdırılmaz, argümana girmez.
#   powershell -File scripts\kasa-ile-calistir.ps1 -Ad AJAN_ANAHTARI -Kayit HEDEF -Program dil.exe çalıştır proje
# Çıkış: 2 kullanım, 3 kayıt yok, 4 izin yok ya da kasa kapalı, 5 değer
# kullanılamaz; başlatılan programın çıkış kodu olduğu gibi döner.
[CmdletBinding(PositionalBinding = $false)]
param(
    [string]$Ad,
    [string]$Kayit,
    [string]$Program,
    [Parameter(ValueFromRemainingArguments = $true)][string[]]$Argumanlar = @()
)
$ErrorActionPreference = "Stop"

function Bitir([int]$Kod, [string]$Ileti) {
    [Console]::Error.WriteLine($Ileti)
    exit $Kod
}

if (-not $Ad -or -not $Kayit -or -not $Program) {
    Bitir 2 "Kullanım: kasa-ile-calistir.ps1 -Ad ORTAM_ADI -Kayit HEDEF -Program YOL [argümanlar]"
}
if ($Ad -cnotmatch '\A[A-Z][A-Z0-9_]{0,63}\z') { Bitir 2 "Ortam adı büyük ASCII harf, rakam ve _ taşımalı." }
if ($Ad -in @("PATH", "PATHEXT", "TEMP", "TMP", "SYSTEMROOT", "WINDIR", "COMSPEC", "PSMODULEPATH", "USERPROFILE", "CREDENTIALS_DIRECTORY")) {
    Bitir 2 "Bu ortam adı ayrılmıştır."
}
# Aynı ad ortamda da varsa öncelik seçilmez (K-339 ile aynı kural).
if ($null -ne [Environment]::GetEnvironmentVariable($Ad)) { Bitir 2 "Bu ad ortamda zaten tanımlı; tek kaynak bırak." }

Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
public static class ZeeKasa {
    [StructLayout(LayoutKind.Sequential, CharSet = CharSet.Unicode)]
    struct Kayit {
        public uint Flags; public uint Type; public IntPtr TargetName; public IntPtr Comment;
        public long LastWritten; public uint BlobSize; public IntPtr Blob; public uint Persist;
        public uint AttributeCount; public IntPtr Attributes; public IntPtr TargetAlias; public IntPtr UserName;
    }
    [DllImport("advapi32.dll", EntryPoint = "CredReadW", CharSet = CharSet.Unicode, SetLastError = true)]
    static extern bool CredRead(string hedef, uint tur, uint bayrak, out IntPtr kayit);
    [DllImport("advapi32.dll")]
    static extern void CredFree(IntPtr kayit);
    // Dönüş 0 ise deger doludur; değilse Win32 hata kodu.
    public static int Oku(string hedef, out byte[] deger) {
        deger = new byte[0];
        IntPtr ham;
        if (!CredRead(hedef, 1, 0, out ham)) { return Marshal.GetLastWin32Error(); }
        try {
            Kayit kayit = (Kayit)Marshal.PtrToStructure(ham, typeof(Kayit));
            deger = new byte[kayit.BlobSize];
            if (kayit.BlobSize > 0) { Marshal.Copy(kayit.Blob, deger, 0, deger.Length); }
            return 0;
        } finally { CredFree(ham); }
    }
}
"@

$baytlar = $null
$hata = [ZeeKasa]::Oku($Kayit, [ref]$baytlar)
switch ($hata) {
    0 { }
    1168 { Bitir 3 "Kasada bu hedefle kayıt yok." }
    5 { Bitir 4 "Kasa okuma izni verilmedi." }
    1312 { Bitir 4 "Bu oturumda kimlik bilgisi kasası yok." }
    default { Bitir 4 "Kasa okunamadı (Win32 $hata)." }
}
# cmdkey ve Kimlik Bilgisi Yöneticisi parolayı UTF-16LE saklar.
if ($baytlar.Length -eq 0 -or $baytlar.Length % 2 -ne 0) { Bitir 5 "Kasadaki değer boş ya da UTF-16 metin değil." }
$deger = [Text.Encoding]::Unicode.GetString($baytlar)
if ($deger -cnotmatch '\A[\x20-\x7e]+\z') { Bitir 5 "Kasadaki değer tek satır yazdırılabilir ASCII değil." }
[Environment]::SetEnvironmentVariable($Ad, $deger, "Process")
$deger = $null
$baytlar = $null
& $Program @Argumanlar
exit $LASTEXITCODE
