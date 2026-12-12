use super::*;

#[test]
fn varsayilan_profil_kritik_limitleri_sifira_birakmaz() {
    let sinirlar = VARSAYILAN_KAYNAK_SINIRLARI;
    assert!(sinirlar.kaynak_bayti() > 0);
    assert!(sinirlar.toplam_kaynak_bayti() >= sinirlar.kaynak_bayti());
    assert!(sinirlar.kaynak_dosyasi() > 0);
    assert!(sinirlar.token_sayisi() > 0);
    assert!(sinirlar.cagri_derinligi() > 0);
    assert!(sinirlar.calistirma_yigin_bayti() > 0);
    // K-178: debug çerçevesi ~194 KiB/düzey ölçüldü; resmî yığın bütün C019
    // derinliğini en az iki kat payla taşımalı (spec/05: taşma değil tanı).
    let debug_duzey_butcesi_bayti = 200 * 1024;
    assert!(
        sinirlar.calistirma_yigin_bayti()
            >= 2 * sinirlar.cagri_derinligi() * debug_duzey_butcesi_bayti,
        "yürütme yığını C019 derinliğini debug çerçeve bütçesiyle iki kat payla taşımalı"
    );
    assert!(sinirlar.calistirma_adimi() > 0);
    assert!(sinirlar.koleksiyon_ogesi() > 0);
    assert!(sinirlar.eszamanli_gorev() > 0);
    assert!(sinirlar.calisma_heap_bayti() >= sinirlar.metin_bayti());
    assert!(sinirlar.ag_baglantisi() > 0);
    assert!(sinirlar.cikti_bayti() > 0 && sinirlar.cikti_olayi() > 0);
    assert!(sinirlar.lsp_acik_belge() > 0);
    assert!(sinirlar.lsp_toplam_belge_bayti() >= sinirlar.kaynak_bayti());
    assert!(sinirlar.lsp_yanit_bayti() > 0);
    assert!(sinirlar.ag().yanit_bayti() > sinirlar.ag().baslik_bayti());
    assert!(sinirlar.http().istek_govde_bayti() > sinirlar.http().istek_baslik_bayti());
    assert!(sinirlar.http().calistirma_zaman_asimi_ms() > 0);
    assert!(sinirlar.web().anonim_oturum_sayisi() <= sinirlar.web().oturum_sayisi());
    assert!(sinirlar.web().anonim_oturum_omru_saniye() <= sinirlar.web().oturum_omru_saniye());
    assert!(sinirlar.web().oran_anahtari_sayisi() > sinirlar.web().oturum_sayisi());
    assert!(sinirlar.web().ucnokta_orani() > sinirlar.web().giris_orani());
    assert!(sinirlar.web().csrf_orani() >= sinirlar.web().giris_orani());
    assert!(sinirlar.web().ucnokta_penceresi_saniye() > 0);
    assert!(sinirlar.web().csrf_penceresi_saniye() > 0);
    assert!(sinirlar.web().giris_penceresi_saniye() > 0);
    assert!(sinirlar.io_izi().alan() <= sinirlar.io_izi().olay());
    assert!(sinirlar.lsp().yanit_bayti() <= sinirlar.lsp().govde_bayti());
    assert!(sinirlar.playground().kaynak_bayti() <= sinirlar.kaynak_bayti());
    assert!(sinirlar.playground().girdi_bayti() < sinirlar.metin_bayti());
    assert!(sinirlar.playground().girdi_satiri() <= sinirlar.koleksiyon_ogesi());
    assert!(sinirlar.paket().dosya_bayti() <= sinirlar.paket().paket_bayti());
    assert!(sinirlar.paket().yayin_bayti() <= sinirlar.paket().paket_bayti());
    assert!(sinirlar.registry().yayin_bayti() <= sinirlar.registry().targets_bayti() as u64);
    assert!(sinirlar.registry().kok_rotasyonu() > 0);
    assert!(sinirlar.tani().sayi() > 0);
    assert!(sinirlar.metadata().deger_bayti() <= sinirlar.metadata().toplam_bayti());
    assert!(sinirlar.veritabani().sorgu_bayti() > 0);
    assert!(sinirlar.veritabani().parametre() > 0);
    assert!(sinirlar.veritabani().parametre_bayti() <= sinirlar.metin_bayti());
    assert!(sinirlar.veritabani().satir() > 0 && sinirlar.veritabani().sutun() > 0);
    assert!(sinirlar.veritabani().sonuc_bayti() <= sinirlar.calisma_heap_bayti());
    assert!(sinirlar.veritabani().goc_dosyasi_bayti() <= sinirlar.veritabani().goc_toplami_bayti());
    assert!(
        sinirlar.kalici_dosya().kilit_yeniden_dene_ms()
            < sinirlar.kalici_dosya().kilit_bekleme_ms()
    );
}

#[test]
fn buyuk_bellek_kaynagi_s045_ile_reddedilir() {
    let kaynak = " ".repeat(VARSAYILAN_KAYNAK_SINIRLARI.kaynak_bayti() + 1);
    let hata = kaynak_boyutunu_denetle(&kaynak).expect_err("sınır aşımı");
    assert_eq!(hata.kod, "S045");
}

#[test]
fn yazma_payi_kalana_eklenir_ve_tabani_asmaz() {
    // K-471: pay yazılan bayta doğrusaldır; taban tavandır, blok bütçesi küçülmez.
    let sinirlar = VARSAYILAN_KAYNAK_SINIRLARI;
    let taban = sinirlar.calistirma_adimi();
    let n = sinirlar.yazma_bayti_adimi();
    assert_eq!(n, 8);
    assert_eq!(sinirlar.yazma_sonrasi_adim(100, 0), 100);
    assert_eq!(sinirlar.yazma_sonrasi_adim(100, 3), 100 + 3 * n);
    assert_eq!(sinirlar.yazma_sonrasi_adim(0, 2), 2 * n);
    assert_eq!(sinirlar.yazma_sonrasi_adim(taban - 1, 64), taban);
    assert_eq!(sinirlar.yazma_sonrasi_adim(taban, 64), taban);
    assert_eq!(sinirlar.yazma_sonrasi_adim(taban + 5, 64), taban + 5);
    assert_eq!(sinirlar.yazma_sonrasi_adim(0, u64::MAX), taban);
}

#[test]
fn blok_birimi_adimi_taban_ustune_bayt_ile_dogrusal_ve_tavanlidir() {
    // K-430 (ZM-F057): taban değişmez; pay alınan bayta doğrusaldır.
    let sinirlar = VARSAYILAN_KAYNAK_SINIRLARI;
    let taban = sinirlar.calistirma_adimi();
    let n = sinirlar.blok_bayti_adimi();
    assert_eq!(taban, 10_000_000);
    assert_eq!(n, 1_024);
    assert_eq!(sinirlar.blok_birimi_adimi(0), taban);
    assert_eq!(sinirlar.blok_birimi_adimi(1), taban + n);
    // Ürünün 256 KiB metin sınırı en pahalı QP/UTF-8 yolunda (≥ ~220 adım/bayt)
    // payla taşınır.
    let govde = 256 * 1024;
    assert!(sinirlar.blok_birimi_adimi(govde) >= taban + 4 * 220 * govde as usize);
    // `bağlantı_blok_sınırı` üst değeri (1 GiB) ile bütçe sonludur; taşma doyar.
    let ust: u64 = 1024 * 1024 * 1024;
    let beklenen = (taban as u128 + n as u128 * ust as u128).min(usize::MAX as u128);
    assert_eq!(sinirlar.blok_birimi_adimi(ust) as u128, beklenen);
    assert_eq!(sinirlar.blok_birimi_adimi(u64::MAX), usize::MAX);
}
