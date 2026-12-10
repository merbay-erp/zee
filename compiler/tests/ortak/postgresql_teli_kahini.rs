//! K-435: PostgreSQL sunucusundan gelen baytların iki denetimi. Birincisi
//! yamalı `postgres-protocol` çerçevesini ayrı yazılmış referansla karşılaştırır;
//! ikincisi Zee'nin kullandığı sürücü oturumunu (el sıkışma + tipli sorgu)
//! bellekteki düşman sunucuyla yürütür: panik yok, asılı kalma yok.

use bytes::BytesMut;
use postgres::fallible_iterator::FallibleIterator;
use postgres_protocol::message::backend::{Header, Message, ZEE_BACKEND_FRAME_LIMIT};
use std::future::Future;
use std::pin::{pin, Pin};
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Waker};
use tokio::io::{AsyncRead, AsyncWrite, ReadBuf};
use tokio_postgres::types::Type;

/// Gövde yineleyicilerini sonuna kadar yürütür; DataRow'u referansla ölçer.
fn govdeyi_yurut(mesaj: &Message, ham: &[u8]) {
    match mesaj {
        Message::DataRow(g) => {
            let gelen = g.ranges().collect::<Vec<_>>().ok().map(|araliklar| {
                araliklar
                    .into_iter()
                    .map(|a| a.map(|a| g.buffer()[a].to_vec()))
                    .collect::<Vec<_>>()
            });
            assert_eq!(gelen, referans_satir(ham), "DataRow referanstan ayrıldı");
        }
        Message::RowDescription(g) => drop(g.fields().count()),
        Message::ParameterDescription(g) => drop(g.parameters().count()),
        Message::ErrorResponse(g) => drop(g.fields().count()),
        Message::NoticeResponse(g) => drop(g.fields().count()),
        Message::CopyInResponse(g) => drop(g.column_formats().count()),
        Message::CopyOutResponse(g) => drop(g.column_formats().count()),
        Message::AuthenticationSasl(g) => drop(g.mechanisms().count()),
        Message::CommandComplete(g) => drop(g.tag().map(str::len)),
        Message::ParameterStatus(g) => drop((g.name().is_ok(), g.value().is_ok())),
        Message::NotificationResponse(g) => drop((g.channel().is_ok(), g.message().is_ok())),
        _ => {}
    }
}

/// Referans DataRow: sayaç (u16) + sütun başına i32 boy; negatif NULL'dır,
/// artan ya da eksik bayt bütün satırı geçersiz kılar.
fn referans_satir(govde: &[u8]) -> Option<Vec<Option<Vec<u8>>>> {
    let (adet, mut kalan) = govde.split_first_chunk::<2>()?;
    let mut satir = Vec::new();
    for _ in 0..u16::from_be_bytes(*adet) {
        let (boy, sonra) = kalan.split_first_chunk::<4>()?;
        kalan = sonra;
        satir.push(match usize::try_from(i32::from_be_bytes(*boy)) {
            Err(_) => None,
            Ok(boy) => {
                let deger = kalan.get(..boy)?;
                kalan = &kalan[boy..];
                Some(deger.to_vec())
            }
        });
    }
    kalan.is_empty().then_some(satir)
}

/// Çerçeve sırasını verilen parça boyuyla okur: `(etiket, boy)` listesi ve
/// akışın hatayla bitip bitmediği.
fn cerceveler(akis: &[u8], parca: usize) -> (Vec<(u8, usize)>, bool) {
    let mut tampon = BytesMut::new();
    let mut liste = Vec::new();
    let mut imlec = 0;
    for dilim in akis.chunks(parca.max(1)) {
        tampon.extend_from_slice(dilim);
        loop {
            let once = tampon.len();
            match Message::parse(&mut tampon) {
                Err(_) => return (liste, true),
                Ok(None) => {
                    assert_eq!(tampon.len(), once, "eksik çerçeve bayt tüketti");
                    assert!(
                        tampon.capacity() <= 2 * (ZEE_BACKEND_FRAME_LIMIT + 1) + akis.len(),
                        "çerçeve sınırını aşan ayırma"
                    );
                    break;
                }
                Ok(Some(mesaj)) => {
                    let boy = once - tampon.len();
                    govdeyi_yurut(&mesaj, &akis[imlec + 5..imlec + boy]);
                    liste.push((akis[imlec], boy));
                    imlec += boy;
                }
            }
        }
    }
    (liste, false)
}

fn cerceve_denetle(akis: &[u8], parca: usize) {
    let butun = cerceveler(akis, akis.len());
    assert_eq!(
        butun,
        cerceveler(akis, parca),
        "parça sınırı sonucu değiştirdi"
    );
    let mut imlec = 0;
    for (etiket, boy) in &butun.0 {
        let bildirilen = u32::from_be_bytes(akis[imlec + 1..imlec + 5].try_into().unwrap());
        assert_eq!((akis[imlec], bildirilen as usize + 1), (*etiket, *boy));
        imlec += boy;
    }
    // Kalan başlık: geçersiz ya da sınır üstü boy beklenmez, hemen reddedilir.
    if let Some(baslik) = akis[imlec..].first_chunk::<5>() {
        let boy = u32::from_be_bytes(baslik[1..].try_into().unwrap()) as usize;
        let gecersiz = !(4..=ZEE_BACKEND_FRAME_LIMIT).contains(&boy);
        assert!(
            !gecersiz || butun.1,
            "geçersiz çerçeve boyu beklemeye alındı"
        );
        assert_eq!(
            Header::parse(baslik).is_err(),
            gecersiz,
            "başlık okuyucusu ayrıldı"
        );
    }
}

#[derive(Default)]
struct Durum {
    kuruldu: bool,
    sorgu_yazildi: bool,
}

/// Düşman sunucu: el sıkışma baytları hemen, sorgu yanıtı ancak istemci ilk
/// `Parse` iletisini yazınca gelir; baytlar bitince bağlantı kapanır.
struct Sunucu {
    el_sikisma: Vec<u8>,
    yanit: Vec<u8>,
    parca: usize,
    durum: Arc<Mutex<Durum>>,
}

impl AsyncRead for Sunucu {
    fn poll_read(
        mut self: Pin<&mut Self>,
        _: &mut Context<'_>,
        hedef: &mut ReadBuf<'_>,
    ) -> Poll<std::io::Result<()>> {
        let adet = self.parca.min(hedef.remaining());
        if !self.el_sikisma.is_empty() {
            let adet = adet.min(self.el_sikisma.len());
            hedef.put_slice(&self.el_sikisma[..adet]);
            self.el_sikisma.drain(..adet);
            return Poll::Ready(Ok(()));
        }
        let (kuruldu, sorgu) = {
            let d = self.durum.lock().unwrap();
            (d.kuruldu, d.sorgu_yazildi)
        };
        if !kuruldu {
            return Poll::Ready(Ok(()));
        }
        if !sorgu {
            return Poll::Pending;
        }
        let adet = adet.min(self.yanit.len());
        hedef.put_slice(&self.yanit[..adet]);
        self.yanit.drain(..adet);
        Poll::Ready(Ok(()))
    }
}

impl AsyncWrite for Sunucu {
    fn poll_write(
        self: Pin<&mut Self>,
        _: &mut Context<'_>,
        veri: &[u8],
    ) -> Poll<std::io::Result<usize>> {
        let mut d = self.durum.lock().unwrap();
        d.sorgu_yazildi |= d.kuruldu && veri.first() == Some(&b'P');
        Poll::Ready(Ok(veri.len()))
    }
    fn poll_flush(self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<std::io::Result<()>> {
        Poll::Ready(Ok(()))
    }
    fn poll_shutdown(self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<std::io::Result<()>> {
        Poll::Ready(Ok(()))
    }
}

/// Oturumun vardığı en ileri nokta (korpus testinin derinlik kanıtı).
#[derive(Debug, PartialEq, Eq)]
pub enum Asama {
    ElSikismaReddi,
    SorguReddi,
    Satirlar(Vec<Vec<Option<String>>>),
}

fn oturum(el_sikisma: &[u8], yanit: &[u8], parca: usize) -> Asama {
    let durum = Arc::new(Mutex::new(Durum::default()));
    let sunucu = Sunucu {
        el_sikisma: el_sikisma.to_vec(),
        yanit: yanit.to_vec(),
        parca: parca.max(1),
        durum: Arc::clone(&durum),
    };
    let mut ayar = tokio_postgres::Config::new();
    ayar.user("zee")
        .password("fuzz")
        .ssl_mode(tokio_postgres::config::SslMode::Disable);
    let mut cx = Context::from_waker(Waker::noop());
    // Her yoklama en az bir bayt tüketir ya da biter; bütçe asılı kalmayı yakalar.
    let butce = 64 + 4 * (el_sikisma.len() + yanit.len());
    let (istemci, baglanti) = {
        let mut baglan = pin!(ayar.connect_raw(sunucu, tokio_postgres::NoTls));
        let sonuc = (0..butce).find_map(|_| match baglan.as_mut().poll(&mut cx) {
            Poll::Ready(sonuc) => Some(sonuc),
            Poll::Pending => None,
        });
        match sonuc.expect("el sıkışma asılı kaldı") {
            Ok(cift) => cift,
            Err(_) => return Asama::ElSikismaReddi,
        }
    };
    durum.lock().unwrap().kuruldu = true;
    let mut baglanti = Some(Box::pin(baglanti));
    let deger = "x".to_string();
    let baglar: [(&(dyn tokio_postgres::types::ToSql + Sync), Type); 1] = [(&deger, Type::TEXT)];
    let mut sorgu = pin!(istemci.query_typed("SELECT $1", &baglar));
    for _ in 0..butce {
        if let Poll::Ready(sonuc) = sorgu.as_mut().poll(&mut cx) {
            let Ok(satirlar) = sonuc else {
                return Asama::SorguReddi;
            };
            // Zee'nin sonuç dönüşümüyle aynı okuma: yalnız metin türleri.
            let metin = |s: &tokio_postgres::Row, i: usize| {
                let metin_mi = matches!(
                    *s.columns()[i].type_(),
                    Type::TEXT | Type::VARCHAR | Type::BPCHAR | Type::NAME
                );
                let deger = s.try_get::<_, Option<&str>>(i).ok().flatten();
                deger.filter(|_| metin_mi).map(str::to_string)
            };
            return Asama::Satirlar(
                satirlar
                    .iter()
                    .map(|s| (0..s.len()).map(|i| metin(s, i)).collect())
                    .collect(),
            );
        }
        if let Some(b) = baglanti.as_mut() {
            if b.as_mut().poll(&mut cx).is_ready() {
                baglanti = None;
            }
        }
    }
    panic!("sorgu asılı kaldı");
}

/// İlk üç bayt: parça boyu ve el sıkışma uzunluğu (u16). Kalanı sunucu akışı.
pub fn denetle(baytlar: &[u8]) -> Asama {
    let Some((ayar, akis)) = baytlar.split_at_checked(3) else {
        return Asama::ElSikismaReddi;
    };
    let parca = usize::from(ayar[0]) + 1;
    cerceve_denetle(akis, parca);
    let kesim = usize::from(u16::from_be_bytes([ayar[1], ayar[2]])).min(akis.len());
    oturum(&akis[..kesim], &akis[kesim..], parca)
}
