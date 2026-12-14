//! K-390 (RFC-0044 B1, ADR-169): DNS sorgu intrinsic'lerinin yorumlayıcı
//! sınırı. Liste sorguları kayıt başına bir Metin sözlüğü verir. Ayrıntılı
//! MX aynı çözümdeki durum, doğrulama ve kanonik adı da taşır. Başarısız
//! Sonuç geçici hatadır (C033, `tür`).
//! `posta.` önekli ilkeller (B1b/B2b) yorumlayici/posta.rs'e dağıtılır.
use super::*;
use crate::dns_teli::{Cozum, DnsHatasi, KayitTuru, KayitVerisi};
use crate::intrinsic::{DNS_ADRES, DNS_MX, DNS_MX_YANITI, DNS_TLSA, DNS_TXT};

/// Tek sorgunun Zee tarafındaki en uzun bütçesi (adaptör de 5 sn ile keser).
const SORGU_MS: i64 = 5_000;

/// İntrinsic eşlemesinin son kolu (faz satır bütçesi): `dns.` önekli kimlik
/// DNS sorgusudur, geri kalanı K-389 kodlanmış dosya işlemleridir.
pub(super) async fn ya_da_kodlanmis_dosya(
    kimlik: &str,
    degerler: &[Deger],
    io: &mut dyn GirdiCikti,
    satir: usize,
) -> Result<Deger, Tani> {
    if kimlik.starts_with("dns.") {
        intrinsic_degerlendir(kimlik, degerler, io, satir).await
    } else if kimlik.starts_with("posta.") {
        super::posta::degerlendir(kimlik, degerler, io, satir)
    } else {
        super::kodlanmis_dosya::degerlendir(kimlik, degerler, io, satir)
    }
}

/// Görevdeyken adaptöre girmeden kardeşlere bir tur verir (HTTP_GETIR gibi).
async fn intrinsic_degerlendir(
    kimlik: &str,
    degerler: &[Deger],
    io: &mut dyn GirdiCikti,
    satir: usize,
) -> Result<Deger, Tani> {
    if gorevde_miyiz() {
        gorev_bekleme_noktasi(0).await;
    }
    let [Deger::Metin(ad)] = degerler else {
        return Err(ic_hata(satir));
    };
    let turler: &[KayitTuru] = match kimlik {
        DNS_MX | DNS_MX_YANITI => &[KayitTuru::Mx],
        DNS_TXT => &[KayitTuru::Txt],
        DNS_ADRES => &[KayitTuru::A, KayitTuru::Aaaa],
        DNS_TLSA => &[KayitTuru::Tlsa],
        _ => return Err(ic_hata(satir)),
    };
    let mut satirlar = Vec::new();
    for tur in turler {
        let sure = son_tarih_kalani(io, satir)?.map_or(SORGU_MS, |(_, kalan)| kalan.min(SORGU_MS));
        let sonuc = io.dns_sorgula(ad, *tur, sure);
        son_tarihi_denetle(io, satir)?;
        match sonuc {
            Ok(cozum) if kimlik == DNS_MX_YANITI => {
                // Boş listeye kayıt eklemeden aynı çözümün üst bilgisini taşı.
                return Ok(Deger::Sonuc {
                    basarili: true,
                    icerik: Box::new(Deger::Yapi(vec![
                        ("durum".into(), metin(cozum.durum.yazimi())),
                        ("doğrulama".into(), Deger::Mantiksal(cozum.dogrulanmis)),
                        ("kanonik_ad".into(), metin(ad_yazimi(&cozum.kanonik_ad))),
                        ("kayıtlar".into(), Deger::Liste(satirlari(&cozum))),
                    ])),
                });
            }
            Ok(cozum) => satirlar.extend(satirlari(&cozum)),
            Err(hata) => return Ok(hata_sonucu(hata)),
        }
    }
    Ok(Deger::Sonuc {
        basarili: true,
        icerik: Box::new(Deger::Liste(satirlar)),
    })
}

fn metin(deger: impl Into<String>) -> Deger {
    Deger::Metin(deger.into())
}

fn ad_yazimi(ad: &str) -> String {
    if ad.is_empty() {
        ".".into()
    } else {
        ad.into()
    }
}

/// Her satırda `ad`, `ttl`, `doğrulanmış` ("doğru"/"yanlış") ve türe özgü alanlar.
fn satirlari(cozum: &Cozum) -> Vec<Deger> {
    let dogrulanmis = if cozum.dogrulanmis {
        "doğru"
    } else {
        "yanlış"
    };
    cozum
        .kayitlar
        .iter()
        .filter_map(|kayit| {
            let mut alanlar = vec![
                ("ad".to_string(), metin(ad_yazimi(&kayit.ad))),
                ("ttl".to_string(), metin(kayit.ttl.to_string())),
                ("doğrulanmış".to_string(), metin(dogrulanmis)),
            ];
            match &kayit.veri {
                KayitVerisi::A(adres) => {
                    alanlar.push(("aile".into(), metin("ipv4")));
                    alanlar.push((
                        "adres".into(),
                        metin(std::net::Ipv4Addr::from(*adres).to_string()),
                    ));
                }
                KayitVerisi::Aaaa(adres) => {
                    alanlar.push(("aile".into(), metin("ipv6")));
                    alanlar.push((
                        "adres".into(),
                        metin(std::net::Ipv6Addr::from(*adres).to_string()),
                    ));
                }
                KayitVerisi::Mx { oncelik, hedef } => {
                    alanlar.push(("öncelik".into(), metin(oncelik.to_string())));
                    alanlar.push(("hedef".into(), metin(ad_yazimi(hedef))));
                }
                // TXT baytları SPF/DKIM için ASCII'dir; UTF-8 olmayan bayt U+FFFD olur.
                KayitVerisi::Txt(baytlar) => {
                    alanlar.push(("metin".into(), metin(String::from_utf8_lossy(baytlar))));
                }
                KayitVerisi::Tlsa {
                    kullanim,
                    secici,
                    esleme,
                    veri,
                } => {
                    alanlar.push(("kullanım".into(), metin(kullanim.to_string())));
                    alanlar.push(("seçici".into(), metin(secici.to_string())));
                    alanlar.push(("eşleme".into(), metin(esleme.to_string())));
                    alanlar.push(("veri".into(), metin(crate::dns_teli::onaltilik(veri))));
                }
                KayitVerisi::Soa { .. } | KayitVerisi::Cname(_) | KayitVerisi::Diger => {
                    return None
                }
            }
            Some(Deger::Sozluk(alanlar))
        })
        .collect()
}

fn hata_sonucu(hata: DnsHatasi) -> Deger {
    Deger::hatali_sonuc(
        "C033",
        format!("DNS sorgusu geçici olarak başarısız: {}", hata.mesaj),
        vec![("tür".into(), metin(hata.tur.yazimi()))],
    )
}
