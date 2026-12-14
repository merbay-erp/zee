//! K-381: bağlantı olaylarının ve işlemlerinin kanonik iz kodlaması.
//!
//! `baglanti_kaydet [ad] → tamsayı sonucu`, `baglanti_bekle [bekleyenler,
//! uyanma] → ok + olaylar | hata`, `baglanti_islemi [kimlik, işlem, …] →
//! satir|tamam|bekle|hata`, `baglanti_gunluk [kimlik, neden] → ∅`.
use super::*;
use crate::yorumlayici::{
    BaglantiIslemi, BaglantiOlayi, BaglantiSonucu, TlsIstemciKaydi, YeniBaglanti,
};

/// Eski TCP izi tek argümanlı kalır.
pub(super) fn kayit_argumanlari(ad: &str, datagram: bool) -> Vec<String> {
    let mut alanlar = vec![ad.to_owned()];
    if datagram {
        alanlar.push("udp".into());
    }
    alanlar
}

pub(super) fn bekle_argumanlari(bekleyenler: &[u64], uyanma: Option<i64>) -> Vec<String> {
    vec![
        bekleyenler
            .iter()
            .map(u64::to_string)
            .collect::<Vec<_>>()
            .join(","),
        uyanma.map_or_else(|| "yok".into(), |an| an.to_string()),
    ]
}

pub(super) fn olaylari_yaz(sonuc: &Result<Vec<BaglantiOlayi>, String>) -> Vec<String> {
    match sonuc {
        Err(hata) => vec!["hata".into(), hata.clone()],
        Ok(olaylar) => {
            let mut alanlar = vec!["ok".to_string()];
            for olay in olaylar {
                match olay {
                    BaglantiOlayi::Yeni(y) => alanlar.extend([
                        "yeni".into(),
                        y.kimlik.to_string(),
                        y.dinleyici.clone(),
                        y.uzak_adres.clone(),
                        y.uzak_kapi.to_string(),
                        y.yerel_kapi.to_string(),
                        bool_yaz(y.tls),
                    ]),
                    BaglantiOlayi::Datagram(y, yuk) => alanlar.extend([
                        "datagram".into(),
                        y.kimlik.to_string(),
                        y.dinleyici.clone(),
                        yuk.len().to_string(),
                        sha256_hex(yuk),
                    ]),
                    BaglantiOlayi::Hazir(kimlik) => {
                        alanlar.extend(["hazir".into(), kimlik.to_string()])
                    }
                    BaglantiOlayi::Kapanis => alanlar.push("kapanis".into()),
                }
            }
            alanlar
        }
    }
}

pub(super) fn olaylari_coz(
    alanlar: &[String],
    oynat: bool,
) -> Result<Result<Vec<BaglantiOlayi>, String>, String> {
    match alanlar {
        [etiket, hata] if etiket == "hata" => return Ok(Err(hata.clone())),
        [etiket, ..] if etiket == "ok" => {}
        _ => return Err("bağlantı beklemesi `ok` ya da `hata` ile başlamalı".into()),
    }
    let sayi = |alan: &str| -> Result<u64, String> {
        alan.parse::<u64>()
            .ok()
            .filter(|n| n.to_string() == alan)
            .ok_or_else(|| "bağlantı kimliği kanonik sayı değil".to_string())
    };
    let kapi = |alan: &str| -> Result<u16, String> {
        alan.parse::<u16>()
            .ok()
            .filter(|n| n.to_string() == alan)
            .ok_or_else(|| "kapı kanonik sayı değil".to_string())
    };
    let mut olaylar = Vec::new();
    let mut kalan = &alanlar[1..];
    while let Some((etiket, geri)) = kalan.split_first() {
        match etiket.as_str() {
            "yeni" if geri.len() >= 6 => {
                olaylar.push(BaglantiOlayi::Yeni(YeniBaglanti {
                    kimlik: sayi(&geri[0])?,
                    dinleyici: geri[1].clone(),
                    uzak_adres: geri[2].clone(),
                    uzak_kapi: kapi(&geri[3])?,
                    yerel_kapi: kapi(&geri[4])?,
                    tls: bool_coz(&geri[5])?,
                }));
                kalan = &geri[6..];
            }
            "datagram" if geri.len() >= 4 => {
                if sayi(&geri[0])? == 0
                    || geri[1].is_empty()
                    || sayi(&geri[2])? > crate::ag_satiri::DATAGRAM_UST as u64
                    || !ozet_mi(&geri[3])
                {
                    return Err("datagram iz alanları geçersiz".into());
                }
                if oynat {
                    return Err("IO izi içerik taşımaz, datagram yeniden oynatılamaz".into());
                }
                kalan = &geri[4..];
            }
            "hazir" if !geri.is_empty() => {
                olaylar.push(BaglantiOlayi::Hazir(sayi(&geri[0])?));
                kalan = &geri[1..];
            }
            "kapanis" => {
                olaylar.push(BaglantiOlayi::Kapanis);
                kalan = geri;
            }
            _ => return Err("bilinmeyen ya da eksik bağlantı olayı".into()),
        }
    }
    Ok(Ok(olaylar))
}

pub(super) fn islem_argumanlari(kimlik: u64, islem: &BaglantiIslemi) -> Vec<String> {
    let mut alanlar = vec![kimlik.to_string()];
    match islem {
        BaglantiIslemi::SatirOku => alanlar.push("oku".into()),
        BaglantiIslemi::SatirYaz(metin) => alanlar.extend(["yaz".into(), metin.clone()]),
        BaglantiIslemi::Kapat => alanlar.push("kapat".into()),
        BaglantiIslemi::TlsBaslat => alanlar.push("tls".into()),
        BaglantiIslemi::NoktaBlogu => alanlar.push("nokta".into()),
        BaglantiIslemi::BaytBlogu(adet) => alanlar.extend(["blok".into(), adet.to_string()]),
        BaglantiIslemi::BaytOku(adet) => alanlar.extend(["bayt".into(), adet.to_string()]),
        BaglantiIslemi::HamOku(adet) => alanlar.extend(["ham_oku".into(), adet.to_string()]),
        BaglantiIslemi::HamYaz(bayt) => {
            alanlar.extend(["ham_yaz".into(), bayt.len().to_string(), sha256_hex(bayt)])
        }
        BaglantiIslemi::ParcaYaz(metin) => alanlar.extend(["parca".into(), metin.clone()]),
        BaglantiIslemi::DosyaAktar(yol) => alanlar.extend(["aktar".into(), yol.clone()]),
        // K-396: içeriksiz iz — yalnız yol ve kodlanmış aralık.
        BaglantiIslemi::Base64Aktar { yol, aralik } => alanlar.extend([
            "aktar_b64".into(),
            yol.clone(),
            aralik.map_or_else(|| "tum".into(), |(k, n)| format!("{k}+{n}")),
        ]),
        BaglantiIslemi::SatirOkuSureli(ms) => alanlar.extend(["oku_sure".into(), ms.to_string()]),
        BaglantiIslemi::Engelle(son) => alanlar.extend([
            "engelle".into(),
            son.map_or_else(|| "yok".into(), |an| an.to_string()),
        ]),
        BaglantiIslemi::GidenBaglan(adres, son) => alanlar.extend([
            "baglan".into(),
            adres.clone(),
            son.map_or_else(|| "yok".into(), |an| an.to_string()),
        ]),
        BaglantiIslemi::TlsIstemci(ad) => alanlar.extend(["tls_istemci".into(), ad.clone()]),
    }
    alanlar
}

pub(super) fn islem_semasi(argumanlar: &[String]) -> Result<(), String> {
    let gecerli = match argumanlar {
        [kimlik, islem] => {
            kanonik_tamsayi::<u64>(kimlik)
                && matches!(islem.as_str(), "oku" | "kapat" | "tls" | "nokta")
        }
        [kimlik, islem, son] if islem == "engelle" => {
            kanonik_tamsayi::<u64>(kimlik) && (son == "yok" || kanonik_tamsayi::<i64>(son))
        }
        [kimlik, islem, _, son] if islem == "baglan" => {
            kimlik == "0" && (son == "yok" || kanonik_tamsayi::<i64>(son))
        }
        [kimlik, islem, _]
            if matches!(islem.as_str(), "yaz" | "parca" | "aktar" | "tls_istemci") =>
        {
            kanonik_tamsayi::<u64>(kimlik)
        }
        [kimlik, islem, sayi] if matches!(islem.as_str(), "blok" | "bayt" | "oku_sure") => {
            kanonik_tamsayi::<u64>(kimlik) && kanonik_tamsayi::<i64>(sayi)
        }
        [kimlik, islem, adet] if islem == "ham_oku" => {
            kanonik_tamsayi::<u64>(kimlik) && kanonik_tamsayi::<u64>(adet)
        }
        [kimlik, islem, adet, ozet] if islem == "ham_yaz" => {
            kanonik_tamsayi::<u64>(kimlik) && kanonik_tamsayi::<u64>(adet) && ozet_mi(ozet)
        }
        [kimlik, islem, _, aralik] if islem == "aktar_b64" => {
            kanonik_tamsayi::<u64>(kimlik)
                && (aralik == "tum"
                    || aralik.split_once('+').is_some_and(|(k, n)| {
                        kanonik_tamsayi::<u64>(k) && kanonik_tamsayi::<u64>(n)
                    }))
        }
        _ => false,
    };
    if gecerli {
        Ok(())
    } else {
        Err("`baglanti_islemi` argümanları geçersiz".into())
    }
}

pub(super) fn sonuc_yaz(sonuc: &BaglantiSonucu) -> Vec<String> {
    match sonuc {
        BaglantiSonucu::Satir(metin) => vec!["satir".into(), metin.clone()],
        BaglantiSonucu::Baytlar(bayt) => {
            vec!["ham".into(), bayt.len().to_string(), sha256_hex(bayt)]
        }
        BaglantiSonucu::Tamam(bayt) => vec!["tamam".into(), bayt.to_string()],
        BaglantiSonucu::Bekle => vec!["bekle".into()],
        BaglantiSonucu::Hata(tur, mesaj) => vec!["hata".into(), tur.clone(), mesaj.clone()],
        BaglantiSonucu::Blok { yol, sha256, bayt } => {
            vec!["blok".into(), yol.clone(), sha256.clone(), bayt.to_string()]
        }
        BaglantiSonucu::Giden(y) => vec![
            "giden".into(),
            y.kimlik.to_string(),
            y.uzak_adres.clone(),
            y.uzak_kapi.to_string(),
            y.yerel_kapi.to_string(),
        ],
        BaglantiSonucu::TlsIstemci(k) => vec![
            "tls_istemci".into(),
            bool_yaz(k.dogrulandi),
            k.dogrulama_hatasi.clone(),
            k.surum.clone(),
            k.takim.clone(),
            k.sunucu_adi.clone(),
            k.sertifika_sha256.clone(),
            k.spki_sha256.clone(),
            k.zincir_sha256.join(" "),
            k.zincir_spki_sha256.join(" "),
            k.dane_ta_sha256.join(" "),
            k.dane_ta_spki_sha256.join(" "),
        ],
    }
}

fn ozet_listesi(alan: &str) -> Vec<String> {
    alan.split(' ')
        .filter(|parca| !parca.is_empty())
        .map(str::to_string)
        .collect()
}

pub(super) fn sonuc_coz(alanlar: &[String]) -> Result<BaglantiSonucu, String> {
    match alanlar {
        [etiket, metin] if etiket == "satir" => Ok(BaglantiSonucu::Satir(metin.clone())),
        [etiket, bayt] if etiket == "tamam" && kanonik_tamsayi::<i64>(bayt) => {
            Ok(BaglantiSonucu::Tamam(bayt.parse().unwrap_or(0)))
        }
        [etiket] if etiket == "bekle" => Ok(BaglantiSonucu::Bekle),
        [etiket, tur, mesaj] if etiket == "hata" => {
            Ok(BaglantiSonucu::Hata(tur.clone(), mesaj.clone()))
        }
        [etiket, yol, sha256, bayt]
            if etiket == "blok"
                && kanonik_tamsayi::<i64>(bayt)
                && sha256.len() == 64
                && sha256
                    .bytes()
                    .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase()) =>
        {
            Ok(BaglantiSonucu::Blok {
                yol: yol.clone(),
                sha256: sha256.clone(),
                bayt: bayt.parse().unwrap_or(0),
            })
        }
        [etiket, kimlik, adres, uzak, yerel]
            if etiket == "giden" && kanonik_tamsayi::<u64>(kimlik) && kimlik != "0" =>
        {
            let kapi = |alan: &str| alan.parse::<u16>().ok().filter(|n| n.to_string() == alan);
            match (kapi(uzak), kapi(yerel)) {
                (Some(uzak_kapi), Some(yerel_kapi)) => Ok(BaglantiSonucu::Giden(YeniBaglanti {
                    kimlik: kimlik.parse().unwrap_or(0),
                    dinleyici: String::new(),
                    uzak_adres: adres.clone(),
                    uzak_kapi,
                    yerel_kapi,
                    tls: false,
                })),
                _ => Err("giden bağlantı kapısı kanonik değil".into()),
            }
        }
        [etiket, dogrulandi, hata, surum, takim, ad, sertifika, spki, zincir, zincir_spki, ek @ ..]
            if etiket == "tls_istemci" =>
        {
            let (dane_ta_sha256, dane_ta_spki_sha256) =
                dane_ta_ozetleri(ek, zincir, zincir_spki, sertifika, spki)?;
            Ok(BaglantiSonucu::TlsIstemci(Box::new(TlsIstemciKaydi {
                dogrulandi: bool_coz(dogrulandi)?,
                dogrulama_hatasi: hata.clone(),
                surum: surum.clone(),
                takim: takim.clone(),
                sunucu_adi: ad.clone(),
                sertifika_sha256: sertifika.clone(),
                spki_sha256: spki.clone(),
                zincir_sha256: ozet_listesi(zincir),
                zincir_spki_sha256: ozet_listesi(zincir_spki),
                dane_ta_sha256,
                dane_ta_spki_sha256,
            })))
        }
        _ => Err("bağlantı işlem sonucu geçersiz".into()),
    }
}

/// Eski B4a izlerinde yol kanıtı yoktur. Sunulan zinciri doğrulanmış
/// sayma. Yeni çiftlerin aynı sıra ve konumda zincirde bulunmasını iste.
fn dane_ta_ozetleri(
    ek: &[String],
    zincir: &str,
    zincir_spki: &str,
    uc: &str,
    uc_spki: &str,
) -> Result<(Vec<String>, Vec<String>), String> {
    if ek.is_empty() {
        return Ok((vec![], vec![]));
    }
    let [sertifikalar, anahtarlar] = ek else {
        return Err("DANE-TA iz alanları eksik veya fazla".into());
    };
    if sertifikalar.is_empty() && anahtarlar.is_empty() {
        return Ok((vec![], vec![]));
    }
    let sinir = crate::ag_satiri::AZAMI_TLS_ZINCIRI;
    let adet = zincir.split(' ').take(sinir + 1).count();
    let mut sunulan = zincir.split(' ').zip(zincir_spki.split(' '));
    if adet > sinir
        || zincir_spki.split(' ').take(sinir + 1).count() != adet
        || !ozet_mi(uc)
        || !ozet_mi(uc_spki)
        || sunulan.next() != Some((uc, uc_spki))
    {
        return Err("DANE-TA izinde uç sertifika veya zincir geçersiz".into());
    }
    let mut gorulen = Vec::new();
    let mut anahtar = anahtarlar.split(' ');
    for sertifika in sertifikalar.split(' ') {
        let spki = anahtar.next().unwrap_or_default();
        if !ozet_mi(sertifika)
            || !ozet_mi(spki)
            || sertifika == uc
            || spki == uc_spki
            || gorulen.contains(&sertifika)
            || !sunulan.any(|cift| cift == (sertifika, spki))
        {
            return Err("DANE-TA izinde çapa özetleri zincirle uyuşmuyor".into());
        }
        gorulen.push(sertifika);
    }
    if anahtar.next().is_some() {
        return Err("DANE-TA izinde fazla SPKI özeti".into());
    }
    Ok((ozet_listesi(sertifikalar), ozet_listesi(anahtarlar)))
}

fn ozet_mi(alan: &str) -> bool {
    alan.len() == 64 && alan.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

pub(super) fn semayi_denetle(olay: &IzOlay) -> Result<(), String> {
    match olay.islem.as_str() {
        "baglanti_kaydet" if matches!(olay.argumanlar.as_slice(), [_, tur] if tur == "udp") => {
            tamsayi_sonuc_semasi(olay, 2)
        }
        "baglanti_kaydet" => tamsayi_sonuc_semasi(olay, 1),
        "baglanti_bekle" => {
            let [bekleyenler, uyanma] = olay.argumanlar.as_slice() else {
                return Err("`baglanti_bekle` iki argüman bekler".into());
            };
            let bekleyenler_gecerli =
                bekleyenler.is_empty() || bekleyenler.split(',').all(kanonik_tamsayi::<u64>);
            if !bekleyenler_gecerli || !(uyanma == "yok" || kanonik_tamsayi::<i64>(uyanma)) {
                return Err("`baglanti_bekle` argümanları geçersiz".into());
            }
            olaylari_coz(&olay.sonuc, false).map(|_| ())
        }
        "baglanti_islemi" => {
            islem_semasi(&olay.argumanlar)?;
            match (olay.argumanlar.as_slice(), olay.sonuc.as_slice()) {
                ([_, islem, adet], [etiket, n, ozet])
                    if islem == "ham_oku" && etiket == "ham" && n == adet && ozet_mi(ozet) =>
                {
                    Ok(())
                }
                ([_, islem, adet, _], [etiket, n])
                    if islem == "ham_yaz" && etiket == "tamam" && n == adet =>
                {
                    Ok(())
                }
                ([_, islem, ..], _) if matches!(islem.as_str(), "ham_oku" | "ham_yaz") => {
                    match sonuc_coz(&olay.sonuc)? {
                        BaglantiSonucu::Bekle | BaglantiSonucu::Hata(..) => Ok(()),
                        _ => Err("ham bayt işleminin sonucu geçersiz".into()),
                    }
                }
                ([_, islem, ad], [etiket, ..])
                    if islem == "tls_istemci" && etiket == "tls_istemci" =>
                {
                    match sonuc_coz(&olay.sonuc)? {
                        BaglantiSonucu::TlsIstemci(k)
                            if !k.dane_ta_sha256.is_empty()
                                && !ad.eq_ignore_ascii_case(&k.sunucu_adi) =>
                        {
                            Err("DANE-TA izinde sunucu adı sorguyla uyuşmuyor".into())
                        }
                        _ => Ok(()),
                    }
                }
                _ => sonuc_coz(&olay.sonuc).map(|_| ()),
            }
        }
        "baglanti_gunluk" => {
            alan_sayisi(olay, 2, 0)?;
            if kanonik_tamsayi::<u64>(&olay.argumanlar[0]) {
                Ok(())
            } else {
                Err("`baglanti_gunluk` kimliği kanonik sayı olmalı".into())
            }
        }
        _ => Err(format!("bilinmeyen işlem: {}", olay.islem)),
    }
}

pub(super) fn kaydet_oynat(
    io: &mut IzYenidenOynatici,
    ad: &str,
    datagram: bool,
) -> Result<i64, String> {
    let sonuc = io.siradaki("baglanti_kaydet", kayit_argumanlari(ad, datagram));
    io.tamsayi_sonuc("baglanti_kaydet", sonuc)
}

pub(super) fn bekle_oynat(
    io: &mut IzYenidenOynatici,
    bekleyenler: &[u64],
    uyanma: Option<i64>,
) -> Result<Vec<BaglantiOlayi>, String> {
    let Some(alanlar) = io.siradaki("baglanti_bekle", bekle_argumanlari(bekleyenler, uyanma))
    else {
        return Err(io
            .hata
            .clone()
            .unwrap_or_else(|| "IO izi uyuşmazlığı".into()));
    };
    olaylari_coz(&alanlar, true).unwrap_or_else(|hata| {
        io.bozuk_sonuc("baglanti_bekle", hata);
        Err(io
            .hata
            .clone()
            .unwrap_or_else(|| "IO izi sonucu bozuk".into()))
    })
}

pub(super) fn islem_oynat(
    io: &mut IzYenidenOynatici,
    kimlik: u64,
    islem: &BaglantiIslemi,
) -> BaglantiSonucu {
    let Some(alanlar) = io.siradaki("baglanti_islemi", islem_argumanlari(kimlik, islem)) else {
        return BaglantiSonucu::hata(
            "kapandı",
            io.hata
                .clone()
                .unwrap_or_else(|| "IO izi uyuşmazlığı".into()),
        );
    };
    if matches!(islem, BaglantiIslemi::HamOku(_)) && alanlar.first().is_some_and(|s| s == "ham") {
        // K-389 ile aynı sınır. Özeti sahte bir veriyle doldurma.
        io.hata_yaz("IO izi içerik taşımaz; başarılı ham bayt okuması yeniden oynatılamaz".into());
        return BaglantiSonucu::hata("kapandı", "IO izinde ham baytlar yok");
    }
    sonuc_coz(&alanlar).unwrap_or_else(|hata| {
        io.bozuk_sonuc("baglanti_islemi", hata);
        BaglantiSonucu::hata("kapandı", "IO izi sonucu bozuk")
    })
}

pub(super) fn gunluk_oynat(io: &mut IzYenidenOynatici, kimlik: u64, neden: &str) {
    let sonuc = io.siradaki("baglanti_gunluk", vec![kimlik.to_string(), neden.into()]);
    io.bos_sonuc("baglanti_gunluk", sonuc);
}
