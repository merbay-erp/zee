# Kritik işlev boyutu ve karmaşıklık eğilimi

<!-- `cd compiler && cargo run --locked --bin islev_egilimi -- --rapor-yaz` üretir. Elle değiştirme. -->

Bu rapor K-144/ADR-041 makine kapısının güncel görünümüdür. Mutlak bir
"iyi işlev N satırdır" kuralı koymaz; incelenmiş tabana göre büyümeyi görünür
kılar. Clippy ölçümü sabit Rust araç zinciriyle üretim `lib` ve `dil` ikilisinde
çalışır; `allow` öznitelikleri `--force-warn` nedeniyle kapıyı atlayamaz.

- İncelenmiş taban: `K-185/K-186/K-187 inceleme: web_istegini_calistir dogrulanmis oturum ortami icin +15 satir; veritabani_bildirimini_al (K-186) ve migration_ust_seviye_kelimeleri (K-187) yeni kritik islev olarak tabana alindi; K-190 elmas birlesimi elmas_tanimlarini_kat yardimcisina ayrildi; K-240 dar inceleme: K-232 lowering/MIME/runtime ve K-234 config/CLI dispatcher kapsaminda yalniz 5 islev yeniden kabul edildi; sorumluluk/girdi/etki sinirlari ve mevcut olumlu-olumsuz testler depo disi inceleme notunda; global buyume payi ayni; K-533 yeni_argumanlarla (GercekIo kurucusu) giris_reddi_saniye alaniyla 80 satira ulasti: govde dallanmasiz alan baslatici listesidir, yeni kritik islev olarak tabana alindi`
- İzlemeye giriş: en az 80 satır veya bilişsel karmaşıklık 12
- Satır gözden geçirme payı: tabanın %10'u; en az +8, en çok +24
- Karmaşıklık gözden geçirme payı: tabanın %20'si; en az +2, en çok +5

| İşlev | Satır taban→güncel (Δ/pay) | Karmaşıklık taban→güncel (Δ/pay) | Durum |
|---|---:|---:|---|
| `compiler/src/ayristirici.rs::aralik_ayristir#1` | 86→86 (+0/+9) | 3→3 (+0/+2) | SABİT |
| `compiler/src/ayristirici.rs::dondur_ayristir#1` | 105→105 (+0/+11) | 4→4 (+0/+2) | SABİT |
| `compiler/src/ayristirici.rs::gore_ayristir#1` | 109→109 (+0/+11) | 12→12 (+0/+3) | SABİT |
| `compiler/src/ayristirici.rs::islem_ayristir#1` | 146→141 (-5/+15) | 8→8 (+0/+2) | İYİLEŞTİ |
| `compiler/src/ayristirici.rs::kullanilan_birimler#1` | 46→46 (+0/+8) | 12→12 (+0/+3) | SABİT |
| `compiler/src/ayristirici.rs::yapi_ayristir#1` | 86→86 (+0/+9) | 7→7 (+0/+2) | SABİT |
| `compiler/src/ayristirici/cumle.rs::cumle_ayristir#1` | 485→507 (+22/+24) | 33→34 (+1/+5) | PAY İÇİNDE |
| `compiler/src/ayristirici/cumle/gorunum.rs::gorunum_dugumu_kur#1` | 91→91 (+0/+10) | 2→2 (+0/+2) | SABİT |
| `compiler/src/ayristirici/ifade.rs::kosul_atomu_ic#1` | 183→189 (+6/+19) | 12→12 (+0/+3) | PAY İÇİNDE |
| `compiler/src/ayristirici/ifade.rs::yapili_kalip_ic#1` | 427→413 (-14/+24) | 54→45 (-9/+5) | İYİLEŞTİ |
| `compiler/src/ayristirici/kimlik_iletisim.rs::yapili_kalip#1` | 92→98 (+6/+10) | 0→0 (+0/+2) | PAY İÇİNDE |
| `compiler/src/bicimleyici.rs::bicimle#1` | 112→112 (+0/+12) | 22→22 (+0/+5) | SABİT |
| `compiler/src/bicimleyici.rs::satiri_parcala#1` | 73→73 (+0/+8) | 15→15 (+0/+3) | SABİT |
| `compiler/src/cli/ayar.rs::cozumle#1` | 94→96 (+2/+10) | 8→8 (+0/+2) | PAY İÇİNDE |
| `compiler/src/cli/web_test_kit.rs::calistir#1` | 97→97 (+0/+10) | 4→4 (+0/+2) | SABİT |
| `compiler/src/cozumleyici.rs::denetle_coklu_hatali_tanimlarla#1` | 54→54 (+0/+8) | 15→15 (+0/+3) | SABİT |
| `compiler/src/cozumleyici/cagri.rs::cagri_denetle#1` | 301→306 (+5/+24) | 7→9 (+2/+2) | PAY İÇİNDE |
| `compiler/src/cozumleyici/cumle.rs::blok_denetle#1` | 1121→1140 (+19/+24) | 3→3 (+0/+2) | PAY İÇİNDE |
| `compiler/src/cozumleyici/donus.rs::donusleri_birlestir#1` | 87→92 (+5/+9) | 9→11 (+2/+2) | PAY İÇİNDE |
| `compiler/src/cozumleyici/etki.rs::cumle_bilgisi#1` | 178→187 (+9/+18) | 12→13 (+1/+3) | PAY İÇİNDE |
| `compiler/src/cozumleyici/etki.rs::denetle#1` | 133→138 (+5/+14) | 5→5 (+0/+2) | PAY İÇİNDE |
| `compiler/src/cozumleyici/etki.rs::ifade_bilgisi#1` | 119→115 (-4/+12) | 7→5 (-2/+2) | İYİLEŞTİ |
| `compiler/src/cozumleyici/ifade.rs::ifade_denetle_ic#1` | 964→984 (+20/+24) | 37→38 (+1/+5) | PAY İÇİNDE |
| `compiler/src/cozumleyici/yetkinlik.rs::cumle_bilgisi#1` | 173→178 (+5/+18) | 8→9 (+1/+2) | PAY İÇİNDE |
| `compiler/src/cozumleyici/yetkinlik.rs::ifade_bilgisi#1` | 112→116 (+4/+12) | 6→6 (+0/+2) | PAY İÇİNDE |
| `compiler/src/eposta.rs::gonder_ic#1` | 87→96 (+9/+9) | 7→7 (+0/+2) | PAY İÇİNDE |
| `compiler/src/eposta/mime.rs::ileti_kur#1` | 93→98 (+5/+10) | 8→8 (+0/+2) | PAY İÇİNDE |
| `compiler/src/gorsel.rs::kucult#1` | 82→77 (-5/+9) | 2→2 (+0/+2) | İYİLEŞTİ |
| `compiler/src/hir/lint.rs::blok#1` | 92→100 (+8/+10) | 17→18 (+1/+4) | PAY İÇİNDE |
| `compiler/src/hir/lint.rs::uyarilari#1` | 64→65 (+1/+8) | 13→13 (+0/+3) | PAY İÇİNDE |
| `compiler/src/invariant/cumle.rs::cumleyi_dogrula#1` | 296→318 (+22/+24) | 13→14 (+1/+3) | PAY İÇİNDE |
| `compiler/src/invariant/ifade.rs::ifadenin_faz_bagini_dogrula#1` | 126→126 (+0/+13) | 5→5 (+0/+2) | SABİT |
| `compiler/src/invariant/ifade.rs::ifadeyi_dogrula#1` | 142→147 (+5/+15) | 4→4 (+0/+2) | PAY İÇİNDE |
| `compiler/src/lib.rs::birim_ozeti#1` | 52→52 (+0/+8) | 14→14 (+0/+3) | SABİT |
| `compiler/src/lib.rs::dosyayi_coz#1` | 109→9 (-100/+11) | 6→1 (-5/+2) | İYİLEŞTİ |
| `compiler/src/lib.rs::dosyayi_coz_oturumlu#1` | 125→114 (-11/+13) | 9→9 (+0/+2) | İYİLEŞTİ |
| `compiler/src/lib.rs::kaynagi_tanilari_kokenlerle#1` | 100→1 (-99/+10) | 10→1 (-9/+2) | İYİLEŞTİ |
| `compiler/src/lib.rs::kaynagi_tanilari_oturumlu#1` | 106→111 (+5/+11) | 11→11 (+0/+3) | PAY İÇİNDE |
| `compiler/src/lsp.rs::mesaj_isle#1` | 195→209 (+14/+20) | 12→12 (+0/+3) | PAY İÇİNDE |
| `compiler/src/lsp.rs::yeniden_adlandirma_plani#1` | 81→80 (-1/+9) | 12→12 (+0/+3) | İYİLEŞTİ |
| `compiler/src/lsp/esitleme.rs::degisim_parametreleri#1` | 39→39 (+0/+8) | 13→13 (+0/+3) | SABİT |
| `compiler/src/main.rs::cikar_komutu#1` | 99→99 (+0/+10) | 6→6 (+0/+2) | SABİT |
| `compiler/src/main.rs::dene_komutu#1` | 80→84 (+4/+8) | 11→10 (-1/+3) | İYİLEŞTİ |
| `compiler/src/main.rs::denetle_yolu#1` | 69→70 (+1/+8) | 12→12 (+0/+3) | PAY İÇİNDE |
| `compiler/src/main.rs::ekle_komutu#1` | 135→135 (+0/+14) | 10→10 (+0/+2) | SABİT |
| `compiler/src/main.rs::govde#1` | 150→165 (+15/+15) | 17→18 (+1/+4) | PAY İÇİNDE |
| `compiler/src/main.rs::io_izi_komutu#1` | 108→113 (+5/+11) | 10→10 (+0/+2) | PAY İÇİNDE |
| `compiler/src/main.rs::istek_al#1` | 113→122 (+9/+12) | 12→14 (+2/+3) | PAY İÇİNDE |
| `compiler/src/main.rs::istek_govdesini_oku#1` | 79→82 (+3/+8) | 12→11 (-1/+3) | İYİLEŞTİ |
| `compiler/src/main.rs::web_istegini_baslat#1` | 85→67 (-18/+9) | 6→6 (+0/+2) | İYİLEŞTİ |
| `compiler/src/main.rs::web_modunu_ayikla#1` | 88→16 (-72/+9) | 4→2 (-2/+2) | İYİLEŞTİ |
| `compiler/src/main.rs::web_modunu_ayikla_temel#1` | 90→90 (+0/+9) | 4→4 (+0/+2) | SABİT |
| `compiler/src/main.rs::yeni_argumanlarla#1` | 80→82 (+2/+8) | 4→4 (+0/+2) | PAY İÇİNDE |
| `compiler/src/morfoloji.rs::eki_uydur#1` | 63→63 (+0/+8) | 13→13 (+0/+3) | SABİT |
| `compiler/src/paket.rs::kilit_metni#1` | 89→89 (+0/+9) | 9→9 (+0/+2) | SABİT |
| `compiler/src/paket.rs::ziyaret_et#1` | 186→186 (+0/+19) | 4→4 (+0/+2) | SABİT |
| `compiler/src/paket/uzak.rs::paketleri_hazirla#1` | 171→171 (+0/+18) | 4→4 (+0/+2) | SABİT |
| `compiler/src/postgresql.rs::migration_ust_seviye_kelimeleri#1` | 77→77 (+0/+8) | 19→19 (+0/+4) | SABİT |
| `compiler/src/proje.rs::bildirimi_oku#1` | 209→230 (+21/+21) | 4→3 (-1/+2) | İYİLEŞTİ |
| `compiler/src/proje.rs::uzak_bagimliliklari_guncelle#1` | 94→94 (+0/+10) | 12→12 (+0/+3) | SABİT |
| `compiler/src/proje.rs::veritabani_bildirimini_al#1` | 92→92 (+0/+10) | 12→12 (+0/+3) | SABİT |
| `compiler/src/registry.rs::targets_yapisini_dogrula#1` | 95→95 (+0/+10) | 5→5 (+0/+2) | SABİT |
| `compiler/src/registry.rs::zinciri_dogrula#1` | 92→92 (+0/+10) | 1→1 (+0/+2) | SABİT |
| `compiler/src/sozcukleyici.rs::sozcukle#1` | 320→333 (+13/+24) | 29→31 (+2/+5) | PAY İÇİNDE |
| `compiler/src/test_kapsami/envanter.rs::cumle#1` | 219→235 (+16/+22) | 11→11 (+0/+3) | PAY İÇİNDE |
| `compiler/src/test_kapsami/envanter.rs::ifade#1` | 95→100 (+5/+10) | 4→4 (+0/+2) | PAY İÇİNDE |
| `compiler/src/web_listener.rs::extract#1` | 104→89 (-15/+11) | 8→7 (-1/+2) | İYİLEŞTİ |
| `compiler/src/yorumlayici.rs::gorevleri_calistir#1` | 136→144 (+8/+14) | 2→2 (+0/+2) | PAY İÇİNDE |
| `compiler/src/yorumlayici.rs::json_nesnesi_ayristir#1` | 96→96 (+0/+10) | 8→8 (+0/+2) | SABİT |
| `compiler/src/yorumlayici/cumle.rs::blok_calistir_async#1` | 815→824 (+9/+24) | 1→1 (+0/+2) | PAY İÇİNDE |
| `compiler/src/yorumlayici/ifade.rs::degerlendir_async#1` | 850→853 (+3/+24) | 1→1 (+0/+2) | PAY İÇİNDE |
| `compiler/src/yorumlayici/io_izi.rs::olay_semasini_denetle#1` | 149→147 (-2/+15) | 20→15 (-5/+4) | İYİLEŞTİ |
| `compiler/src/yorumlayici/kaynak.rs::deger_heap_bayti#1` | 101→109 (+8/+11) | 8→8 (+0/+2) | PAY İÇİNDE |
| `compiler/src/yorumlayici/kimlik_iletisim.rs::intrinsic_degerlendir#1` | 125→116 (-9/+13) | 4→4 (+0/+2) | İYİLEŞTİ |
| `compiler/src/yorumlayici/web_istek.rs::web_istegini_calistir#1` | 113→124 (+11/+12) | 9→10 (+1/+2) | PAY İÇİNDE |

Eşik aşımı otomatik bir tasarım hükmü değildir; işi durdurup işlevi bölme veya
gerekçeli yeni tabanı aynı kod incelemesinde kabul etme zorunluluğudur. Düşüşler
tabanı kendiliğinden aşağı çekmez; böylece küçük artışlarla borç gizlenemez.
