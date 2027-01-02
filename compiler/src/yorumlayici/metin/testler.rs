//! K-566: aynı bağlı yaz cümlesinde küçük değer ve 16 MiB sınırının iki yanı.

use super::*;
use num_bigint::BigInt;

fn yaz(program: CalistirmaProgrami<'_>, sayi: Ondalik) -> (Result<(), Tani>, Vec<String>) {
    // Milyonlarca basamağı ayrıştırmamak için yalnız ilk atamanın değerini
    // hazır bağla. İkinci satırdaki dönüşüm ve çıktı denetimi yorumlayıcıda.
    let _butce = CalistirmaButcesiNobetcisi::yeni();
    let mut ortam = Ortam::default();
    ortama_yaz(&mut ortam, "sayı", ondalik_degeri(sayi), 1).unwrap();
    let mut io = ToplayanIo::yeni(Vec::new());
    let cumleler = &program.program().cumleler[1..];
    let sonuc = blok_calistir(cumleler, &mut ortam, program, &mut io, 0);
    (sonuc.map(|_| ()), io.cikti)
}

#[test]
fn ondalik_gosterimleri_metin_sinirini_asinca_c024_verir() {
    let sinir = crate::kaynak_sinirlari::VARSAYILAN_KAYNAK_SINIRLARI.metin_bayti();
    assert_eq!(sinir, 16 * 1024 * 1024);
    // Ölçeği 1 olan negatif katsayı için üst sınırı ilk kez bütçeyi aşan
    // bit sayıları. Kuruş ve binlik ayraçları da hesaba girer.
    for (ozellik, beklenen, bit, binlikli) in [
        ("metni", "-1638,4", 55_732_698u32, None),
        ("json metni", "-1638.4", 55_732_698, None),
        ("kuruşlusu", "-1638,40", 55_732_695, Some(false)),
        ("binlikli kuruşlusu", "-1.638,40", 41_799_522, Some(true)),
    ] {
        let kaynak = format!("sayı 1,0 olsun\nsayının {ozellik} yaz\n");
        let derleme = crate::kaynagi_fazli_derle(&kaynak).unwrap();
        let program = CalistirmaProgrami::Hir(derleme.hir());
        let (sonuc, cikti) = yaz(program, Ondalik::katsayidan(-16_384, 1));
        sonuc.unwrap();
        assert_eq!(cikti, [beklenen], "{ozellik}");

        let deger = |n: u32| Ondalik::yeni(BigInt::from(-1i8) << (n - 1), 1);
        let boyut = |sayi: &Ondalik| match binlikli {
            Some(binlik) => sayi.kuruslu_metin_bayti_ust_siniri(binlik),
            None => sayi.metin_bayti_ust_siniri(),
        };
        // Binlik noktası eklendiğinde sınır bir yerine iki baytla geçilir.
        let onceki = boyut(&deger(bit - 1));
        assert_eq!(onceki, sinir - usize::from(binlikli == Some(true)));
        metin_sinirini_denetle(onceki, 2).unwrap();

        // Eski hesap geri gelirse dev bir metin üretmeye kalkışma.
        let buyuk = deger(bit);
        assert_eq!(boyut(&buyuk), sinir + 1, "{ozellik}");
        let (sonuc, cikti) = yaz(program, buyuk);
        let tani = sonuc.expect_err("aşım reddedilmeli");
        assert_eq!(tani.kod, "C024", "{ozellik}");
        assert_eq!((tani.satir, tani.sutun, tani.uzunluk), (2, 1, 1));
        assert_eq!(
            tani.mesaj,
            "Metin 16777217 bayt; güvenli profil 16 MiB sınırını aşıyor."
        );
        assert!(cikti.is_empty(), "{ozellik}");
    }
}
