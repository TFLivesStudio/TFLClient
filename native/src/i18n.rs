//! Full 10-language i18n engine backed by RC8's translation tables and real SVG flags.
//! Supports built-in locales (`es-419`, `en-US`, `pt-BR`, `de-DE`, `ru-RU`, `hi-IN`, `ja-JP`,
//! `fr-FR`, `tr-TR`, `ko-KR`) plus declarative `.tfl` addon language overrides.
use std::collections::{BTreeMap, HashMap};
use std::sync::OnceLock;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LangOption {
    pub locale: &'static str,
    pub name: &'static str,
    pub flag: &'static str,
}

pub const BUILTIN_LANGS: &[LangOption] = &[
    LangOption { locale: "es-419", name: "Español", flag: "es.svg" },
    LangOption { locale: "en-US", name: "English", flag: "us.svg" },
    LangOption { locale: "pt-BR", name: "Português", flag: "br.svg" },
    LangOption { locale: "de-DE", name: "Deutsch", flag: "de.svg" },
    LangOption { locale: "ru-RU", name: "Русский", flag: "ru.svg" },
    LangOption { locale: "hi-IN", name: "हिन्दी", flag: "in.svg" },
    LangOption { locale: "ja-JP", name: "日本語", flag: "jp.svg" },
    LangOption { locale: "fr-FR", name: "Français", flag: "fr.svg" },
    LangOption { locale: "tr-TR", name: "Türkçe", flag: "tr.svg" },
    LangOption { locale: "ko-KR", name: "한국어", flag: "kr.svg" },
];

pub fn normalize_locale(raw: &str) -> &str {
    match raw.trim() {
        "es" | "es-ES" | "es-MX" | "es-419" | "" => "es-419",
        "en" | "en-GB" | "en-US" => "en-US",
        other => other,
    }
}

pub fn lang_option(locale: &str) -> LangOption {
    let norm = normalize_locale(locale);
    BUILTIN_LANGS
        .iter()
        .copied()
        .find(|l| l.locale.eq_ignore_ascii_case(norm))
        .unwrap_or(BUILTIN_LANGS[0])
}

fn locale_col(locale: &str) -> Option<usize> {
    // Column order in RC8 translation files:
    // English source | pt-BR | de-DE | ru-RU | hi-IN | ja-JP | fr-FR | tr-TR | ko-KR
    match normalize_locale(locale) {
        "pt-BR" => Some(0),
        "de-DE" => Some(1),
        "ru-RU" => Some(2),
        "hi-IN" => Some(3),
        "ja-JP" => Some(4),
        "fr-FR" => Some(5),
        "tr-TR" => Some(6),
        "ko-KR" => Some(7),
        _ => None,
    }
}

fn parse_ts_rows(src: &str, out: &mut HashMap<String, [String; 8]>) {
    for raw_line in src.lines() {
        let line = raw_line.trim().trim_end_matches(',');
        let inner = if let Some(s) = line.strip_prefix('\'').and_then(|s| s.strip_suffix('\'')) {
            s.replace("\\'", "'")
        } else if let Some(s) = line.strip_prefix('"').and_then(|s| s.strip_suffix('"')) {
            s.replace("\\\"", "\"")
        } else {
            continue;
        };
        if !inner.contains('|') {
            continue;
        }
        let parts: Vec<&str> = inner.split('|').collect();
        if parts.len() == 9 {
            let key = parts[0].trim();
            if !key.is_empty() && !out.contains_key(key) {
                out.insert(
                    key.to_owned(),
                    [
                        parts[1].trim().to_owned(),
                        parts[2].trim().to_owned(),
                        parts[3].trim().to_owned(),
                        parts[4].trim().to_owned(),
                        parts[5].trim().to_owned(),
                        parts[6].trim().to_owned(),
                        parts[7].trim().to_owned(),
                        parts[8].trim().to_owned(),
                    ],
                );
            }
        }
    }
}

fn ts_table() -> &'static HashMap<String, [String; 8]> {
    static TABLE: OnceLock<HashMap<String, [String; 8]>> = OnceLock::new();
    TABLE.get_or_init(|| {
        let mut map = HashMap::with_capacity(1400);
        for src in [
            include_str!("../../src/lib/i18n/translations/core.ts"),
            include_str!("../../src/lib/i18n/translations/workflows.ts"),
            include_str!("../../src/lib/i18n/translations/details.ts"),
            include_str!("../../src/lib/i18n/translations/advanced.ts"),
            include_str!("../../src/lib/i18n/translations/extra.ts"),
        ] {
            parse_ts_rows(src, &mut map);
        }
        map
    })
}

/// Curated dictionary covering every core GPUI navigation, settings, server,
/// creation, Selection, and addon label across all 10 locales.
const CURATED: &[(&str, [&str; 8])] = &[
    // (en, [pt, de, ru, hi, ja, fr, tr, ko])
    ("Play", ["Jogar", "Spielen", "Играть", "खेलें", "プレイ", "Jouer", "Oyna", "플레이"]),
    ("Library", ["Biblioteca", "Bibliothek", "Библиотека", "लाइब्रेरी", "ライブラリ", "Bibliothèque", "Kütüphane", "라이브러리"]),
    ("Servers", ["Servidores", "Server", "Серверы", "सर्वर", "サーバー", "Serveurs", "Sunucular", "서버"]),
    ("Character", ["Personagem", "Charakter", "Персонаж", "चरित्र", "キャラクター", "Personnage", "Karakter", "캐릭터"]),
    ("Settings", ["Configurações", "Einstellungen", "Настройки", "सेटिंग्स", "設定", "Paramètres", "Ayarlar", "설정"]),
    ("General", ["Geral", "Allgemein", "Общие", "सामान्य", "一般", "Général", "Genel", "일반"]),
    ("Appearance", ["Aparência", "Darstellung", "Внешний вид", "रूप-रंग", "外観", "Apparence", "Görünüm", "외관"]),
    ("Backgrounds", ["Fundos", "Hintergründe", "Фоны", "पृष्ठभूमि", "背景", "Arrière-plans", "Arka planlar", "배경"]),
    ("Minecraft & Java", ["Minecraft e Java", "Minecraft & Java", "Minecraft и Java", "Minecraft और Java", "Minecraft と Java", "Minecraft et Java", "Minecraft ve Java", "Minecraft 및 Java"]),
    ("Accounts", ["Contas", "Konten", "Аккаунты", "खाते", "アカウント", "Comptes", "Hesaplar", "계정"]),
    ("Console & monitoring", ["Console e monitoramento", "Konsole & Überwachung", "Консоль и мониторинг", "कंसोल और निगरानी", "コンソールと監視", "Console et suivi", "Konsol ve izleme", "콘솔 및 모니터링"]),
    ("Addons", ["Addons", "Addons", "Аддоны", "एड-ऑन", "アドオン", "Extensions", "Eklentiler", "애드온"]),
    ("Integrations", ["Integrações", "Integrationen", "Интеграции", "एकीकरण", "連携", "Intégrations", "Entegrasyonlar", "통합"]),
    ("Updates", ["Atualizações", "Updates", "Обновления", "अपडेट", "アップデート", "Mises à jour", "Güncellemeler", "업데이트"]),
    ("Advanced mode", ["Modo avançado", "Erweiterter Modus", "Расширенный режим", "उन्नत मोड", "詳細モード", "Mode avancé", "Gelişmiş mod", "고급 모드"]),
    ("Language", ["Idioma", "Sprache", "Язык", "भाषा", "言語", "Langue", "Dil", "언어"]),
    ("Launcher language", ["Idioma do launcher", "Launcher-Sprache", "Язык лаунчера", "लॉन्चर भाषा", "ランチャー言語", "Langue du launcher", "Başlatıcı dili", "런처 언어"]),
    ("Data folder & instances", ["Pasta de dados e instâncias", "Datenordner & Instanzen", "Папка данных и экземпляры", "डेटा फ़ोल्डर और इंस्टेंस", "データフォルダとインスタンス", "Dossier de données et instances", "Veri klasörü ve örnekler", "데이터 폴더 및 인스턴스"]),
    ("Copy path", ["Copiar caminho", "Pfad kopieren", "Копировать путь", "पथ कॉपी करें", "パスをコピー", "Copier le chemin", "Yolu kopyala", "경로 복사"]),
    ("Open folder", ["Abrir pasta", "Ordner öffnen", "Открыть папку", "फ़ोल्डर खोलें", "フォルダを開く", "Ouvrir le dossier", "Klasörü aç", "폴더 열기"]),
    ("Visual style", ["Estilo visual", "Visueller Stil", "Визуальный стиль", "दृश्य शैली", "ビジュアルスタイル", "Style visuel", "Görsel stil", "비주얼 스타일"]),
    ("Themes", ["Temas", "Designs", "Темы", "थीम", "テーマ", "Thèmes", "Temalar", "테마"]),
    ("Dark", ["Escuro", "Dunkel", "Тёмная", "डार्क", "ダーク", "Sombre", "Koyu", "다크"]),
    ("Light", ["Claro", "Hell", "Светлая", "लाइट", "ライト", "Clair", "Açık", "라이트"]),
    ("Accent color", ["Cor de destaque", "Akzentfarbe", "Цвет акцента", "एक्सेंट रंग", "アクセントカラー", "Couleur d'accent", "Vurgu rengi", "강조 색상"]),
    ("Home organization", ["Organização do início", "Startseite anpassen", "Организация главной", "होम व्यवस्था", "ホーム構成", "Organisation de l'accueil", "Ana sayfa düzeni", "홈 구성"]),
    ("Quick play", ["Acesso rápido", "Schnellstart", "Быстрый доступ", "त्वरित खेल", "クイックプレイ", "Accès rapide", "Hızlı erişim", "빠른 실행"]),
    ("My servers", ["Meus servidores", "Meine Server", "Мои серверы", "मेरे सर्वर", "マイサーバー", "Mes serveurs", "Sunucularım", "내 서버"]),
    ("Recent activity", ["Atividade recente", "Letzte Aktivität", "Недавняя активность", "हालिया गतिविधि", "最近のアクティビティ", "Activité récente", "Son etkinlik", "최근 활동"]),
    ("System status", ["Estado do sistema", "Systemstatus", "Состояние системы", "सिस्टम स्थिति", "システム情報", "État du système", "Sistem durumu", "시스템 상태"]),
    ("Customize home", ["Personalizar início", "Startseite anpassen", "Настроить главную", "होम कस्टमाइज़ करें", "ホームをカスタマイズ", "Personnaliser l'accueil", "Ana sayfayı özelleştir", "홈 사용자 지정"]),
    ("Static", ["Estáticos", "Statisch", "Статические", "स्थिर", "静止画", "Statiques", "Statik", "정적"]),
    ("Animated", ["Animados", "Animiert", "Анимированные", "एनिमेटेड", "アニメーション", "Animés", "Hareketli", "애니메이션"]),
    ("Upload image", ["Enviar imagem", "Bild hochladen", "Загрузить изображение", "छवि अपलोड करें", "画像をアップロード", "Importer une image", "Görsel yükle", "이미지 업로드"]),
    ("Create instance", ["Criar instância", "Instanz erstellen", "Создать экземпляр", "इंस्टेंस बनाएँ", "インスタンス作成", "Créer une instance", "Örnek oluştur", "인스턴스 만들기"]),
    ("New instance", ["Nova instância", "Neue Instanz", "Новый экземпляр", "नया इंस्टेंस", "新規インスタンス", "Nouvelle instance", "Yeni örnek", "새 인스턴스"]),
    ("Create server", ["Criar servidor", "Server erstellen", "Создать сервер", "सर्वर बनाएँ", "サーバー作成", "Créer un serveur", "Sunucu oluştur", "서버 만들기"]),
    ("Import", ["Importar", "Importieren", "Импорт", "आयात", "インポート", "Importer", "İçe aktar", "가져오기"]),
    ("Public", ["Públicos", "Öffentlich", "Публичные", "सार्वजनिक", "公開", "Publics", "Herkese açık", "공개"]),
    ("My instances", ["Mis instâncias", "Meine Instanzen", "Мои экземпляры", "मेरे इंस्टेंस", "マイインスタンス", "Mes instances", "Örneklerim", "내 인스턴스"]),
    ("Saved", ["Salvos", "Gespeichert", "Сохранённые", "सहेजे गए", "保存済み", "Enregistrés", "Kaydedilenler", "저장됨"]),
    ("Refresh ping", ["Atualizar ping", "Ping aktualisieren", "Обновить пинг", "पिंग रीफ़्रेश करें", "Ping 更新", "Actualiser le ping", "Pingi yenile", "핑 새로고침"]),
    ("Featured servers", ["Servidores em destaque", "Empfohlene Server", "Популярные серверы", "विशेष सर्वर", "おすすめサーバー", "Serveurs en vedette", "Öne çıkan sunucular", "추천 서버"]),
    ("All", ["Todos", "Alle", "Все", "सभी", "すべて", "Tous", "Tümü", "전체"]),
    ("Original", ["Original", "Original", "Оригинал", "मूल", "標準", "Original", "Orijinal", "기본"]),
    ("Most players", ["Mais jogadores", "Meiste Spieler", "Больше игроков", "सर्वाधिक खिलाड़ी", "プレイヤー順", "Plus de joueurs", "En çok oyuncu", "인원순"]),
    ("Lowest ping", ["Menor ping", "Niedrigster Ping", "Меньший пинг", "सबसे कम पिंग", "低 Ping", "Ping le plus bas", "En düşük ping", "낮은 핑"]),
    ("Notifications & activity", ["Notificações e atividade", "Benachrichtigungen & Aktivität", "Уведомления и активность", "सूचनाएँ और गतिविधि", "通知とアクティビティ", "Notifications et activité", "Bildirimler ve etkinlik", "알림 및 활동"]),
    ("In progress", ["Em andamento", "Läuft", "Выполняется", "प्रगति पर", "進行中", "En cours", "Devam ediyor", "진행 중"]),
    ("History", ["Histórico", "Verlauf", "История", "इतिहास", "履歴", "Historique", "Geçmiş", "기록"]),
    ("Clear", ["Limpar", "Leeren", "Очистить", "साफ़ करें", "クリア", "Effacer", "Temizle", "지우기"]),
    ("Search…", ["Buscar…", "Suchen…", "Поиск…", "खोजें…", "検索…", "Rechercher…", "Ara…", "검색…"]),
    ("Search instances…", ["Buscar instâncias…", "Instanzen suchen…", "Поиск экземпляров…", "इंस्टेंस खोजें…", "インスタンスを検索…", "Rechercher des instances…", "Örnek ara…", "인스턴스 검색…"]),
    ("Search server or IP…", ["Buscar servidor ou IP…", "Server oder IP suchen…", "Поиск сервера или IP…", "सर्वर या IP खोजें…", "サーバーまたは IP を検索…", "Rechercher un serveur ou IP…", "Sunucu veya IP ara…", "서버 또는 IP 검색…"]),
    ("Minimum memory (Xms)", ["Memória mínima (Xms)", "Min. Arbeitsspeicher (Xms)", "Мин. память (Xms)", "न्यूनतम मेमोरी (Xms)", "最小メモリ (Xms)", "Mémoire minimale (Xms)", "Minimum bellek (Xms)", "최소 메모리 (Xms)"]),
    ("Maximum memory (Xmx)", ["Memória máxima (Xmx)", "Max. Arbeitsspeicher (Xmx)", "Макс. память (Xmx)", "अधिकतम मेमोरी (Xmx)", "最大メモリ (Xmx)", "Mémoire maximale (Xmx)", "Maksimum bellek (Xmx)", "최대 메모리 (Xmx)"]),
    ("Java runtimes", ["Runtimes Java", "Java-Laufzeitumgebungen", "Среды выполнения Java", "Java रनटाइम", "Java ランタイム", "Environnements Java", "Java çalışma zamanları", "Java 런타임"]),
    ("Check", ["Verificar", "Prüfen", "Проверить", "जाँचें", "確認", "Vérifier", "Denetle", "확인"]),
    ("Available", ["Disponível", "Verfügbar", "Доступно", "उपलब्ध", "利用可能", "Disponible", "Kullanılabilir", "사용 가능"]),
    ("Auto-download", ["Download automático", "Automatischer Download", "Автозагрузка", "ऑटो-डाउनलोड", "自動ダウンロード", "Téléchargement auto", "Otomatik indir", "자동 다운로드"]),
    ("Reset view", ["Restaurar vista", "Ansicht zurücksetzen", "Сбросить вид", "दृश्य रीसेट करें", "視点をリセット", "Réinitialiser la vue", "Görünümü sıfırla", "시점 초기화"]),
    ("Wide", ["Largo", "Breit", "Широкий", "चौड़ा", "ワイド", "Large", "Geniş", "일반"]),
    ("My skins", ["Minhas skins", "Meine Skins", "Мои скины", "मेरी स्किन", "マイスキン", "Mes skins", "Kaplamalarım", "내 스킨"]),
    ("My capes", ["Minhas capas", "Meine Umhänge", "Мои плащи", "मेरे केप", "マイマント", "Mes capes", "Pelerinlerim", "내 망토"]),
    ("Try a PNG", ["Testar um PNG", "PNG testen", "Попробовать PNG", "PNG आज़माएँ", "PNG を試す", "Tester un PNG", "PNG dene", "PNG 테스트"]),
    ("Add addon", ["Adicionar addon", "Addon hinzufügen", "Добавить аддон", "एड-ऑन जोड़ें", "アドオンを追加", "Ajouter une extension", "Eklenti ekle", "애드온 추가"]),
    ("Refresh list", ["Atualizar lista", "Liste aktualisieren", "Обновить список", "सूची रीफ़्रेश करें", "一覧を更新", "Actualiser la liste", "Listeyi yenile", "목록 새로고침"]),
    ("Install", ["Instalar", "Installieren", "Установить", "इंस्टॉल करें", "インストール", "Installer", "Yükle", "설치"]),
    ("Enable", ["Ativar", "Aktivieren", "Включить", "सक्षम करें", "有効にする", "Activer", "Etkinleştir", "활성화"]),
    ("Disable", ["Desativar", "Deaktivieren", "Отключить", "अक्षम करें", "無効にする", "Désactiver", "Devre dışı bırak", "비활성화"]),
    ("Rollback", ["Reverter", "Zurücksetzen", "Откатить", "रोलबैक", "ロールバック", "Restaurer", "Geri al", "롤백"]),
    ("Remove", ["Remover", "Entfernen", "Удалить", "हटाएँ", "削除", "Retirer", "Kaldır", "제거"]),
    ("Close", ["Fechar", "Schließen", "Закрыть", "बंद करें", "閉じる", "Fermer", "Kapat", "닫기"]),
    ("Cancel", ["Cancelar", "Abbrechen", "Отмена", "रद्द करें", "キャンセル", "Annuler", "İptal", "취소"]),
    ("Next →", ["Próximo →", "Weiter →", "Далее →", "अगला →", "次へ →", "Suivant →", "İleri →", "다음 →"]),
    ("← Back", ["← Voltar", "← Zurück", "← Назад", "← वापस", "← 戻る", "← Retour", "← Geri", "← 뒤로"]),
    ("Custom instance", ["Personalizada", "Benutzerdefiniert", "Пользовательская", "कस्टम इंस्टेंस", "カスタム", "Personnalisée", "Özel örnek", "사용자 지정"]),
    ("Local customization", ["Personalização local", "Lokale Anpassung", "Локальная настройка", "स्थानीय अनुकूलन", "ローカルカスタマイズ", "Personnalisation locale", "Yerel özelleştirme", "로컬 사용자 지정"]),
    ("Archived instances", ["Instâncias arquivadas", "Archivierte Instanzen", "Архивные экземпляры", "संग्रहीत इंस्टेंस", "アーカイブ済みインスタンス", "Instances archivées", "Arşivlenen örnekler", "보관된 인스턴스"]),
    ("No instances. Create your first instance or import a .mrpack.", ["Nenhuma instância. Crie sua primeira ou importe um .mrpack.", "Keine Instanzen. Erstelle deine erste oder importiere eine .mrpack.", "Нет экземпляров. Создайте первый или импортируйте .mrpack.", "कोई इंस्टेंस नहीं। पहला बनाएँ या .mrpack आयात करें।", "インスタンスがありません。作成または .mrpack をインポートしてください。", "Aucune instance. Créez-en une ou importez un .mrpack.", "Örnek yok. İlk örneğini oluştur veya .mrpack içe aktar.", "인스턴스가 없습니다. 새로 만들거나 .mrpack을 가져오세요."]),
    ("Click an instance to open it.", ["Clique em uma instância para abri-la.", "Klicke auf eine Instanz, um sie zu öffnen.", "Нажмите на экземпляр, чтобы открыть его.", "खोलने के लिए किसी इंस्टेंस पर क्लिक करें।", "インスタンスをクリックして開きます。", "Cliquez sur une instance pour l'ouvrir.", "Açmak için bir örneğe tıkla.", "인스턴스를 클릭해 여세요."]),
    ("Quick connect", ["Conexão direta", "Direktverbindung", "Прямое подключение", "सीधा कनेक्ट", "ダイレクト接続", "Connexion directe", "Doğrudan bağlantı", "직접 연결"]),
    ("Add server", ["Adicionar servidor", "Server hinzufügen", "Добавить сервер", "सर्वर जोड़ें", "サーバーを追加", "Ajouter un serveur", "Sunucu ekle", "서버 추가"]),
];

pub fn tr_with_addon<'a>(
    locale: &str,
    es: &'a str,
    en: &'a str,
    addon_messages: Option<&'a BTreeMap<String, String>>,
) -> &'a str {
    let norm = normalize_locale(locale);
    if norm == "es-419" {
        return es;
    }
    if norm == "en-US" {
        return en;
    }
    if let Some(map) = addon_messages
        && let Some(val) = map.get(en)
    {
        return val.as_str();
    }
    if let Some(col) = locale_col(norm) {
        if let Some((_, row)) = CURATED.iter().find(|(k, _)| *k == en) {
            return row[col];
        }
        if let Some(row) = ts_table().get(en) {
            let s = row[col].as_str();
            if !s.is_empty() {
                return s;
            }
        }
    }
    en
}

pub fn tr<'a>(locale: &str, es: &'a str, en: &'a str) -> &'a str {
    tr_with_addon(locale, es, en, None)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_rc8_tables_and_translates_all_ten_locales() {
        assert!(ts_table().len() > 200, "expected RC8 TS table entries, got {}", ts_table().len());
        assert_eq!(tr("es-419", "Jugar", "Play"), "Jugar");
        assert_eq!(tr("en-US", "Jugar", "Play"), "Play");
        assert_eq!(tr("pt-BR", "Jugar", "Play"), "Jogar");
        assert_eq!(tr("de-DE", "Jugar", "Play"), "Spielen");
        assert_eq!(tr("ru-RU", "Jugar", "Play"), "Играть");
        assert_eq!(tr("hi-IN", "Jugar", "Play"), "खेलें");
        assert_eq!(tr("ja-JP", "Jugar", "Play"), "プレイ");
        assert_eq!(tr("fr-FR", "Jugar", "Play"), "Jouer");
        assert_eq!(tr("tr-TR", "Jugar", "Play"), "Oyna");
        assert_eq!(tr("ko-KR", "Jugar", "Play"), "플레이");
        assert_eq!(normalize_locale("es"), "es-419");
        assert_eq!(normalize_locale("en"), "en-US");
    }
}
