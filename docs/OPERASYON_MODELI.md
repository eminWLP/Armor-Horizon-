# OPERASYON MODELİ — Durmadan geliştirme kuralları

## 1. Neden bu belge var
Önceki modelde ajan, bir insan kararı bekleyen tek bir iş yüzünden tüm döngüyü durdurdu. Hata tasarımdaydı: onay gerektiren iş, bağımsız işleri de bloke ediyordu. Bu belge o hatayı kaldırır.

## 2. Tek durdurma yolu: `docs/DURDUR`
Sonsuz döngüyü yalnızca insan durdurur: `docs/DURDUR` dosyasını oluşturur. Ajan her atomik adımın sonunda bu dosyanın varlığını kontrol eder. Varsa mevcut adımı tamamlar, kaydeder ve döngüyü durdurur. Dosya yoksa çalışma devam eder.

## 3. Engel izolasyonu
- Bir iş insan kararı veya bilgisi bekliyorsa `BLOKE-İNSAN` olarak işaretlenir. Döngü durmaz.
- Ajan, bloke olmayan bir sonraki en yüksek öncelikli işe geçer.
- Aynı kapı üç kez kırmızıysa ve neden anlaşılamadıysa iş `BLOKE-TEKNİK` olur. Ajan teşhis notunu yazar ve devam eder.

## 4. Varsayılan karar protokolü
Balans, içerik ve arayüz kararlarında ajan makul bir varsayılan uygular:
1. Varsayılan bir yapılandırma bayrağının arkasına yazılır.
2. `docs/ONAY_KAYITLARI.md` içine "VARSAYILAN UYGULANDI — İNCELEME BEKLİYOR" kaydı düşülür.
3. Gerekçe belgelenir: Anayasa maddesi, akran oyun ölçüsü, ölçüm veya tasarım ilkesi.
4. İnsan istediği zaman değiştirir. Ajan bu değişiklik için beklemez.

## 5. Geri alınamaz kararlar
Şunlar için ajan bir dal ve PR taslağı açar, ana akışa birleştirmez, diğer işlere devam eder:
- Lisans değişikliği.
- Veri toplama veya gizlilik politikası değişikliği.
- Üretimde `0.0.0.0` bağlama.
- Yayınlanmış bir protokolü kıran değişiklik.
- Anayasa metninin değiştirilmesi.

## 6. Hata dayanıklılığı
- Model sağlayıcı 503 veya kapasite hatası verirse: üstel geri çekilme ile yeniden dene (30 sn, 60 sn, 120 sn, en fazla 30 dk). Pes etme; durma.
- Her atomik adımdan sonra commit yapılır ve HANDOFF'a kısa not düşülür. Kesinti olursa yeniden başlatma bu noktadan devam eder.
- Commit'ler push edilemiyorsa çalışma sürer; push bir sonraki döngüde yeniden denenir.

## 7. Döngü çıktısı
Her döngü sonunda HANDOFF'a şunlar yazılır:
- Tamamlanan iş ID'leri.
- Kapı sonuçları: komut ve sonuç.
- Değişen dosyalar.
- Ölçüm değerleri.
- Açık bloklar.
- Sonraki üç iş.

Döngü sonu işareti: `DÖNGÜ_TAMAM`. Hedef tamamlandı işaretleri (`GOAL_COMPLETE` ve benzeri) yasaktır. Bu proje için bitiş noktası yoktur.

## 8. Yasaklar
- "Bitti" veya "tamamlandı" iddiası; kanıtsız ölçüm.
- Ücretli araç, servis veya varlık.
- GPL veya AGPL kodu MIT projeye kopyalamak (fikir öğrenmek serbesttir).
- Test silmek, `#[ignore]` eklemek, kapıyı gevşetmek.
- Ana akışta `0.0.0.0` bağlamak.

## 9. Ücretsizlik ilkesi
Her yeni araç, varlık ve servis ücretsiz ve açık lisanslı olmalıdır. Ücretli bir seçenek gerekiyorsa önce ücretsiz alternatif aranır. Bulunamazsa `docs/BACKLOG_V2.md` içine "ücretsiz alternatif yok" notuyla eklenir.

## 10. Ritim
- Her döngüde en fazla üç iş ve en fazla bir büyük iş.
- Her beş döngüde bir: rakip ve akran taraması; `docs/ARASTIRMA_TUR.md` güncellenir.
- Her on döngüde bir: tam denetim. Kapılar, ölçümler ve belge doğruluğu kontrol edilir.
