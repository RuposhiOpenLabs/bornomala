use crate::layout::LayoutDefinition;

/// A single Bengali conjunct (যুক্তবর্ণ) entry with structural breakdown and search metadata.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct JuktobornoEntry {
    pub conjunct: &'static str,
    pub components: &'static str,
    pub example: &'static str,
    pub phonetic_hint: &'static str,
    pub keywords: &'static str,
}

/// Categories for the Bengali & typography symbol palette.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SymbolCategory {
    BanglaCurrency,
    Typography,
    Math,
}

impl SymbolCategory {
    pub fn display_name(&self) -> &'static str {
        match self {
            SymbolCategory::BanglaCurrency => "বাংলা ও মুদ্রা",
            SymbolCategory::Typography => "বিরামচিহ্ন ও প্রতীক",
            SymbolCategory::Math => "গণিত",
        }
    }
}

/// A clickable symbol entry in the Symbol Palette.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SymbolEntry {
    pub glyph: &'static str,
    pub label: &'static str,
    pub category: SymbolCategory,
    pub keywords: &'static str,
}

static JUKTOBORNO_CATALOG: &[JuktobornoEntry] = &[
    JuktobornoEntry { conjunct: "ক্ষ", components: "ক + ্ + ষ", example: "শিক্ষা, পরীক্ষা", phonetic_hint: "kkh / kSh", keywords: "k kh sh shiksha porikkha পরীক্ষা শিক্ষা" },
    JuktobornoEntry { conjunct: "জ্ঞ", components: "জ + ্ + ঞ", example: "জ্ঞান, বিজ্ঞান", phonetic_hint: "gg / jNG", keywords: "j g n biggan gyan বিজ্ঞান জ্ঞান" },
    JuktobornoEntry { conjunct: "ঞ্চ", components: "ঞ + ্ + চ", example: "অঞ্চল, সঞ্চয়", phonetic_hint: "nch / NGc", keywords: "n c ch onchol অঞ্ছল অঞ্চল" },
    JuktobornoEntry { conjunct: "ঞ্ছ", components: "ঞ + ্ + ছ", example: "বাঞ্ছা, লাঞ্ছনা", phonetic_hint: "nchh", keywords: "n ch lanchona বাঞ্ছা" },
    JuktobornoEntry { conjunct: "ঞ্জ", components: "ঞ + ্ + জ", example: "নিরঞ্জন, অঞ্জলি", phonetic_hint: "nj / NGj", keywords: "n j onjoli অঞ্জলি" },
    JuktobornoEntry { conjunct: "ঞ্ঝ", components: "ঞ + ্ + ঝ", example: "ঝঞ্ঝা", phonetic_hint: "njh", keywords: "n jh jhonjha ঝঞ্ঝা" },
    JuktobornoEntry { conjunct: "ত্ত", components: "ত + ্ + ত", example: "উত্তর, দত্ত", phonetic_hint: "tt", keywords: "t tt uttor উত্তর" },
    JuktobornoEntry { conjunct: "ত্থ", components: "ত + ্ + থ", example: "উত্থান, অশ্বত্থ", phonetic_hint: "tth", keywords: "t th utthan উত্থান" },
    JuktobornoEntry { conjunct: "ত্ম", components: "ত + ্ + ম", example: "আত্মা, মহাত্মা", phonetic_hint: "tm", keywords: "t m atma আত্মা" },
    JuktobornoEntry { conjunct: "ত্র", components: "ত + ্ + র", example: "ছাত্র, পাত্র", phonetic_hint: "tr", keywords: "t r chatro মাত্র ছাত্র" },
    JuktobornoEntry { conjunct: "ত্র্য", components: "ত + ্ + র + ্ + য", example: "বৈচিত্র্য, দারিদ্র্য", phonetic_hint: "try", keywords: "t r y boichitro বৈচিত্র্য" },
    JuktobornoEntry { conjunct: "ক্ত", components: "ক + ্ + ত", example: "রক্ত, শক্ত", phonetic_hint: "kt", keywords: "k t rokto shokto রক্ত" },
    JuktobornoEntry { conjunct: "ক্র", components: "ক + ্ + র", example: "চক্র, বিক্রম", phonetic_hint: "kr", keywords: "k r chokro চক্র" },
    JuktobornoEntry { conjunct: "ক্ল", components: "ক + ্ + ল", example: "ক্লাস, ক্লান্ত", phonetic_hint: "kl", keywords: "k l class klanto ক্লান্ত" },
    JuktobornoEntry { conjunct: "ক্ষ্ম", components: "ক + ্ + ষ + ্ + ম", example: "লক্ষ্মী, সূক্ষ্ম", phonetic_hint: "kShm / kkhm", keywords: "k sh m lokkhi সূক্ষ্ম" },
    JuktobornoEntry { conjunct: "ক্ব", components: "ক + ্ + ব", example: "পক্ব", phonetic_hint: "kw", keywords: "k w b pokko পক্ব" },
    JuktobornoEntry { conjunct: "ঙ্ক", components: "ঙ + ্ + ক", example: "অঙ্ক, শঙ্কা", phonetic_hint: "nk / Ngk", keywords: "ng k onko অঙ্ক" },
    JuktobornoEntry { conjunct: "ঙ্গ", components: "ঙ + ্ + গ", example: "বঙ্গ, অঙ্গ", phonetic_hint: "ng / Ngg", keywords: "ng g bongo বঙ্গ" },
    JuktobornoEntry { conjunct: "ঙ্ক্ষ", components: "ঙ + ্ + ক + ্ + ষ", example: "আকাঙ্ক্ষা", phonetic_hint: "nkSh / ngkkh", keywords: "ng k sh akankha আকাঙ্ক্ষা" },
    JuktobornoEntry { conjunct: "ট্ট", components: "ট + ্ + ট", example: "চট্টগ্রাম, ঠাট্টা", phonetic_hint: "TT", keywords: "t chattogram চট্টগ্রাম" },
    JuktobornoEntry { conjunct: "ড্ড", components: "ড + ্ + ড", example: "আড্ডা", phonetic_hint: "DD", keywords: "d adda আড্ডা" },
    JuktobornoEntry { conjunct: "ণ্ট", components: "ণ + ্ + ট", example: "ঘণ্টা, কণ্টক", phonetic_hint: "NT", keywords: "n t ghonta ঘণ্টা" },
    JuktobornoEntry { conjunct: "ণ্ঠ", components: "ণ + ্ + ঠ", example: "কণ্ঠ, লুণ্ঠন", phonetic_hint: "NTh", keywords: "n th kontho কণ্ঠ" },
    JuktobornoEntry { conjunct: "ণ্ড", components: "ণ + ্ + ড", example: "কাণ্ড, দণ্ড", phonetic_hint: "ND", keywords: "n d kando কান্ড" },
    JuktobornoEntry { conjunct: "ণ্ণ", components: "ণ + ্ + ণ", example: "বিষণ্ণ, অক্ষুণ্ণ", phonetic_hint: "NN", keywords: "n bishonno বিষণ্ণ" },
    JuktobornoEntry { conjunct: "দ্দ", components: "দ + ্ + দ", example: "উদ্দেশ্য, খদ্দর", phonetic_hint: "dd", keywords: "d uddesho উদ্দেশ্য" },
    JuktobornoEntry { conjunct: "দ্ধ", components: "দ + ্ + ধ", example: "যুদ্ধ, বুদ্ধ", phonetic_hint: "ddh", keywords: "d dh juddho যুদ্ধ" },
    JuktobornoEntry { conjunct: "দ্ব", components: "দ + ্ + ব", example: "দ্বীপ, দ্বিতীয়", phonetic_hint: "dw / db", keywords: "d w b dwip দ্বীপ" },
    JuktobornoEntry { conjunct: "দ্ভ", components: "দ + ্ + ভ", example: "অদ্ভুত, উদ্ভব", phonetic_hint: "dbh / dv", keywords: "d bh v odbhut অদ্ভুত" },
    JuktobornoEntry { conjunct: "দ্ম", components: "দ + ্ + ম", example: "পদ্ম, ছদ্ম", phonetic_hint: "dm", keywords: "d m poddo পদ্ম" },
    JuktobornoEntry { conjunct: "ন্ত", components: "ন + ্ + ত", example: "শান্ত, অন্তর", phonetic_hint: "nt", keywords: "n t shanto শান্ত" },
    JuktobornoEntry { conjunct: "ন্তু", components: "ন + ্ + ত + ু", example: "কিন্তু, জন্তু", phonetic_hint: "ntu", keywords: "n t u kintu কিন্তু" },
    JuktobornoEntry { conjunct: "ন্ত্র", components: "ন + ্ + ত + ্ + র", example: "যন্ত্র, মন্ত্র", phonetic_hint: "ntr", keywords: "n t r jontro যন্ত্র" },
    JuktobornoEntry { conjunct: "ন্দ", components: "ন + ্ + দ", example: "আনন্দ, সুন্দর", phonetic_hint: "nd", keywords: "n d anondo আনন্দ সুন্দর" },
    JuktobornoEntry { conjunct: "ন্ধ", components: "ন + ্ + ধ", example: "বন্ধ, গন্ধ", phonetic_hint: "ndh", keywords: "n dh bondho গন্ধ বন্ধ" },
    JuktobornoEntry { conjunct: "ন্ন", components: "ন + ্ + ন", example: "অন্ন, ভিন্ন", phonetic_hint: "nn", keywords: "n bhinno ভিন্ন" },
    JuktobornoEntry { conjunct: "ন্ব", components: "ন + ্ + ব", example: "অন্বয়, সমন্বয়", phonetic_hint: "nw / nb", keywords: "n w b somonnoy সমন্বয়" },
    JuktobornoEntry { conjunct: "ন্ম", components: "ন + ্ + ম", example: "জন্ম, উন্মুক্ত", phonetic_hint: "nm", keywords: "n m jonmo জন্ম" },
    JuktobornoEntry { conjunct: "প্ত", components: "প + ্ + ত", example: "সপ্তাহ, প্রাপ্ত", phonetic_hint: "pt", keywords: "p t shopta প্রাপ্ত" },
    JuktobornoEntry { conjunct: "প্র", components: "প + ্ + র", example: "প্রথম, প্রশ্ন", phonetic_hint: "pr", keywords: "p r prothom প্রশ্ন" },
    JuktobornoEntry { conjunct: "প্ল", components: "প + ্ + ল", example: "প্লাবন, বিপ্লব", phonetic_hint: "pl", keywords: "p l biplob বিপ্লব" },
    JuktobornoEntry { conjunct: "ব্ধ", components: "ব + ্ + ধ", example: "শব্দ, লব্ধ", phonetic_hint: "bdh", keywords: "b dh shobdo শব্দ" },
    JuktobornoEntry { conjunct: "ব্দ", components: "ব + ্ + দ", example: "শব্দ, অব্দ", phonetic_hint: "bd", keywords: "b d shobdo শব্দ" },
    JuktobornoEntry { conjunct: "ভ্র", components: "ভ + ্ + র", example: "ভ্রমণ, শুভ্র", phonetic_hint: "bhr / vr", keywords: "bh v r bhromon ভ্রমণ" },
    JuktobornoEntry { conjunct: "ম্প", components: "ম + ্ + প", example: "সম্পর্ক, কম্পন", phonetic_hint: "mp", keywords: "m p shomporko সম্পর্ক" },
    JuktobornoEntry { conjunct: "ম্ব", components: "ম + ্ + ব", example: "লম্বা, সম্বল", phonetic_hint: "mb", keywords: "m b lomba লম্বা" },
    JuktobornoEntry { conjunct: "ম্ভ", components: "ম + ্ + ভ", example: "সম্ভব, দম্ভ", phonetic_hint: "mbh / mv", keywords: "m bh v shombhob সম্ভব" },
    JuktobornoEntry { conjunct: "ম্ম", components: "ম + ্ + ম", example: "সম্মান, আম্মা", phonetic_hint: "mm", keywords: "m shomman সম্মান" },
    JuktobornoEntry { conjunct: "ম্ল", components: "ম + ্ + ল", example: "অম্ল, ম্লান", phonetic_hint: "ml", keywords: "m l omlo অম্ল" },
    JuktobornoEntry { conjunct: "শ্চ", components: "শ + ্ + চ", example: "নিশ্চয়, পশ্চিম", phonetic_hint: "shc", keywords: "sh c nishchoy নিশ্চয়" },
    JuktobornoEntry { conjunct: "শ্র", components: "শ + ্ + র", example: "শ্রম, আশ্রম", phonetic_hint: "shr", keywords: "sh r shrom শ্রম" },
    JuktobornoEntry { conjunct: "শ্ল", components: "শ + ্ + ল", example: "শ্লীল, বিশ্লেষণ", phonetic_hint: "shl", keywords: "sh l bishleshon বিশ্লেষণ" },
    JuktobornoEntry { conjunct: "ষ্ক", components: "ষ + ্ + ক", example: "পরিষ্কার, পুরস্কার", phonetic_hint: "Shk", keywords: "sh k porishkar পরিষ্কার" },
    JuktobornoEntry { conjunct: "ষ্ট", components: "ষ + ্ + ট", example: "কষ্ট, মিষ্টি", phonetic_hint: "ShT", keywords: "sh t koshto মিষ্টি কষ্ট" },
    JuktobornoEntry { conjunct: "ষ্ঠ", components: "ষ + ্ + ঠ", example: "শ্রেষ্ঠ, অনুষ্ঠান", phonetic_hint: "ShTh", keywords: "sh th shreshtho শ্রেষ্ঠ" },
    JuktobornoEntry { conjunct: "ষ্ণ", components: "ষ + ্ + ণ", example: "কৃষ্ণ, তৃষ্ণা", phonetic_hint: "ShN", keywords: "sh n krishno কৃষ্ণ" },
    JuktobornoEntry { conjunct: "ষ্প", components: "ষ + ্ + প", example: "পুষ্প, নিষ্পাপ", phonetic_hint: "Shp", keywords: "sh p pushpo পুষ্প" },
    JuktobornoEntry { conjunct: "স্ক", components: "স + ্ + ক", example: "স্কুল, নমস্কার", phonetic_hint: "sk", keywords: "s k school স্কুল" },
    JuktobornoEntry { conjunct: "স্ত", components: "স + ্ + ত", example: "সমস্ত, বস্তু", phonetic_hint: "st", keywords: "s t shomosto সমস্ত" },
    JuktobornoEntry { conjunct: "স্থ", components: "স + ্ + থ", example: "স্থান, স্বাস্থ্য", phonetic_hint: "sth", keywords: "s th sthan স্থান" },
    JuktobornoEntry { conjunct: "স্ন", components: "স + ্ + ন", example: "স্নান, স্নেহ", phonetic_hint: "sn", keywords: "s n sneho স্নেহ" },
    JuktobornoEntry { conjunct: "স্প", components: "স + ্ + প", example: "স্পষ্ট, স্পর্শ", phonetic_hint: "sp", keywords: "s p sposhto স্পষ্ট" },
    JuktobornoEntry { conjunct: "স্ফ", components: "স + ্ + ফ", example: "বিস্ফোরণ", phonetic_hint: "sph", keywords: "s ph bisforon বিস্ফোরণ" },
    JuktobornoEntry { conjunct: "স্ব", components: "স + ্ + ব", example: "স্বাধীন, স্বপ্ন", phonetic_hint: "sw", keywords: "s w swadhin স্বাধীন" },
    JuktobornoEntry { conjunct: "স্ম", components: "স + ্ + ম", example: "স্মৃতি, বিস্ময়", phonetic_hint: "sm", keywords: "s m smriti স্মৃতি" },
    JuktobornoEntry { conjunct: "হ্ম", components: "হ + ্ + ম", example: "ব্রাহ্মণ, ব্রহ্ম", phonetic_hint: "hm", keywords: "h m brahmon ব্রাহ্মণ" },
    JuktobornoEntry { conjunct: "হ্ণ", components: "হ + ্ + ণ", example: "অপরাহ্ণ, পূর্বাহ্ণ", phonetic_hint: "hN", keywords: "h n oporahno অপরাহ্ণ" },
    JuktobornoEntry { conjunct: "হ্ন", components: "হ + ্ + ন", example: "চিহ্ন, আহ্নিক", phonetic_hint: "hn", keywords: "h n chihno চিহ্ন" },
    JuktobornoEntry { conjunct: "হ্র", components: "হ + ্ + র", example: "হ্রদ, হ্রাস", phonetic_hint: "hr", keywords: "h r hrod হ্রদ" },
    JuktobornoEntry { conjunct: "হ্ল", components: "হ + ্ + ল", example: "আহ্লাদ", phonetic_hint: "hl", keywords: "h l ahlad আহ্লাদ" },
    JuktobornoEntry { conjunct: "র‍্য", components: "র + ZWJ + ্ + য", example: "র‍্যাব, র‍্যাঙ্ক", phonetic_hint: "rya / r`y", keywords: "r y zwj rab র‍্যাব" },
    JuktobornoEntry { conjunct: "ণ্ড্র", components: "ণ + ্ + ড + ্ + র", example: "পাণ্ড্র, পণ্ড্র", phonetic_hint: "NDr", keywords: "n d r পণ্ড্র" },
    JuktobornoEntry { conjunct: "স্ত্ব", components: "স + ্ + ত + ্ + ব", example: "তত্ত্বস্ত্ব", phonetic_hint: "stw", keywords: "s t w" },
];

static SYMBOL_PALETTE: &[SymbolEntry] = &[
    // Bangla & Currency
    SymbolEntry { glyph: "৳", label: "টাকা (Taka)", category: SymbolCategory::BanglaCurrency, keywords: "taka currency bangla" },
    SymbolEntry { glyph: "।", label: "দাঁড়ি (Dari)", category: SymbolCategory::BanglaCurrency, keywords: "dari fullstop bangla" },
    SymbolEntry { glyph: "॥", label: "দ্বিদাঁড়ি (Double Dari)", category: SymbolCategory::BanglaCurrency, keywords: "double dari" },
    SymbolEntry { glyph: "ৎ", label: "খণ্ড ত (Khanda Ta)", category: SymbolCategory::BanglaCurrency, keywords: "khanda ta" },
    SymbolEntry { glyph: "ঁ", label: "চন্দ্রবিন্দু (Chandrabindu)", category: SymbolCategory::BanglaCurrency, keywords: "chandrabindu" },
    SymbolEntry { glyph: "ং", label: "অনুস্বার (Anusvara)", category: SymbolCategory::BanglaCurrency, keywords: "onushar" },
    SymbolEntry { glyph: "ঃ", label: "বিসর্গ (Visarga)", category: SymbolCategory::BanglaCurrency, keywords: "bisorgo" },
    SymbolEntry { glyph: "₹", label: "রুপি (Rupee)", category: SymbolCategory::BanglaCurrency, keywords: "rupee currency" },
    SymbolEntry { glyph: "$", label: "ডলার (Dollar)", category: SymbolCategory::BanglaCurrency, keywords: "dollar currency" },
    SymbolEntry { glyph: "€", label: "ইউরো (Euro)", category: SymbolCategory::BanglaCurrency, keywords: "euro currency" },
    SymbolEntry { glyph: "£", label: "পাউন্ড (Pound)", category: SymbolCategory::BanglaCurrency, keywords: "pound currency" },
    SymbolEntry { glyph: "ৄ", label: "ঋ-কার দীর্ঘ", category: SymbolCategory::BanglaCurrency, keywords: "ri kar" },
    // Typography & Marks
    SymbolEntry { glyph: "—", label: "Em Dash", category: SymbolCategory::Typography, keywords: "dash hyphen" },
    SymbolEntry { glyph: "–", label: "En Dash", category: SymbolCategory::Typography, keywords: "dash range" },
    SymbolEntry { glyph: "•", label: "বুলেট (Bullet)", category: SymbolCategory::Typography, keywords: "bullet list dot" },
    SymbolEntry { glyph: "…", label: "Ellipsis", category: SymbolCategory::Typography, keywords: "dots ellipsis" },
    SymbolEntry { glyph: "‘", label: "বাঁ সিঙ্গেল কোট", category: SymbolCategory::Typography, keywords: "quote left single" },
    SymbolEntry { glyph: "’", label: "ডান সিঙ্গেল কোট", category: SymbolCategory::Typography, keywords: "quote right single" },
    SymbolEntry { glyph: "“", label: "বাঁ ডাবল কোট", category: SymbolCategory::Typography, keywords: "quote left double" },
    SymbolEntry { glyph: "”", label: "ডান ডাবল কোট", category: SymbolCategory::Typography, keywords: "quote right double" },
    SymbolEntry { glyph: "©", label: "কপিরাইট (Copyright)", category: SymbolCategory::Typography, keywords: "copyright c" },
    SymbolEntry { glyph: "®", label: "রেজিস্টার্ড (Registered)", category: SymbolCategory::Typography, keywords: "registered trademark" },
    SymbolEntry { glyph: "™", label: "ট্রেডমার্ক (TM)", category: SymbolCategory::Typography, keywords: "trademark tm" },
    SymbolEntry { glyph: "°", label: "ডিগ্রি (Degree)", category: SymbolCategory::Typography, keywords: "degree temp angle" },
    SymbolEntry { glyph: "✓", label: "টিক চিহ্ন (Check)", category: SymbolCategory::Typography, keywords: "check tick yes" },
    SymbolEntry { glyph: "✕", label: "ক্রস চিহ্ন (Cross)", category: SymbolCategory::Typography, keywords: "cross close no" },
    SymbolEntry { glyph: "→", label: "ডান তীর (Right Arrow)", category: SymbolCategory::Typography, keywords: "arrow right" },
    SymbolEntry { glyph: "←", label: "বাম তীর (Left Arrow)", category: SymbolCategory::Typography, keywords: "arrow left" },
    // Math
    SymbolEntry { glyph: "×", label: "গুণ (Multiply)", category: SymbolCategory::Math, keywords: "multiply times" },
    SymbolEntry { glyph: "÷", label: "ভাগ (Divide)", category: SymbolCategory::Math, keywords: "divide division" },
    SymbolEntry { glyph: "±", label: "প্লাস-মাইনাস", category: SymbolCategory::Math, keywords: "plus minus" },
    SymbolEntry { glyph: "≠", label: "সমান নয় (Not Equal)", category: SymbolCategory::Math, keywords: "not equal" },
    SymbolEntry { glyph: "≈", label: "প্রায় সমান (Approx)", category: SymbolCategory::Math, keywords: "approx" },
    SymbolEntry { glyph: "≤", label: "ছোট বা সমান", category: SymbolCategory::Math, keywords: "less equal" },
    SymbolEntry { glyph: "≥", label: "বড় বা সমান", category: SymbolCategory::Math, keywords: "greater equal" },
    SymbolEntry { glyph: "√", label: "বর্গমূল (Sqrt)", category: SymbolCategory::Math, keywords: "sqrt root" },
    SymbolEntry { glyph: "∞", label: "অসীম (Infinity)", category: SymbolCategory::Math, keywords: "infinity" },
    SymbolEntry { glyph: "π", label: "পাই (Pi)", category: SymbolCategory::Math, keywords: "pi math" },
    SymbolEntry { glyph: "∑", label: "সমষ্টি (Sigma)", category: SymbolCategory::Math, keywords: "sum sigma" },
    SymbolEntry { glyph: "%", label: "শতাংশ (Percent)", category: SymbolCategory::Math, keywords: "percent" },
];

/// Returns the built-in Bengali conjunct (Juktoborno) catalog.
pub fn juktoborno_catalog() -> &'static [JuktobornoEntry] {
    JUKTOBORNO_CATALOG
}

/// Filters the Juktoborno catalog by Bangla conjunct, component letters, example, or phonetic keywords.
pub fn filter_juktobornos(query: &str) -> Vec<&'static JuktobornoEntry> {
    let q = query.trim().to_lowercase();
    if q.is_empty() {
        return JUKTOBORNO_CATALOG.iter().collect();
    }
    JUKTOBORNO_CATALOG
        .iter()
        .filter(|e| {
            e.conjunct.contains(&q)
                || e.components.contains(&q)
                || e.example.to_lowercase().contains(&q)
                || e.phonetic_hint.to_lowercase().contains(&q)
                || e.keywords.to_lowercase().contains(&q)
        })
        .collect()
}

/// Returns the built-in categorized symbol palette.
pub fn symbol_palette() -> &'static [SymbolEntry] {
    SYMBOL_PALETTE
}

/// Filters symbols by optional category and optional search query.
pub fn filter_symbols(
    category: Option<SymbolCategory>,
    query: &str,
) -> Vec<&'static SymbolEntry> {
    let q = query.trim().to_lowercase();
    SYMBOL_PALETTE
        .iter()
        .filter(|s| category.map_or(true, |c| s.category == c))
        .filter(|s| {
            q.is_empty()
                || s.glyph.contains(&q)
                || s.label.to_lowercase().contains(&q)
                || s.keywords.to_lowercase().contains(&q)
        })
        .collect()
}

/// Converts a Windows Virtual-Key code into a human-friendly keycap name.
fn vk_to_keycap_name(vk: &str) -> String {
    if let Ok(code) = vk.parse::<u32>() {
        match code {
            32 => return "Space".to_string(),
            48..=57 => return ((code as u8) as char).to_string(),
            65..=90 => return ((code as u8) as char).to_string(),
            186 => return ";".to_string(),
            187 => return "=".to_string(),
            188 => return ",".to_string(),
            189 => return "-".to_string(),
            190 => return ".".to_string(),
            191 => return "/".to_string(),
            192 => return "`".to_string(),
            219 => return "[".to_string(),
            220 => return "\\".to_string(),
            221 => return "]".to_string(),
            222 => return "'".to_string(),
            _ => {}
        }
    }
    vk.to_string()
}

fn find_key_for_char(layout: &LayoutDefinition, target: &str) -> Option<String> {
    let mut keys: Vec<_> = layout.keys.iter().collect();
    keys.sort_by_key(|(k, _)| k.parse::<u32>().unwrap_or(u32::MAX));
    for (vk, entry) in keys {
        let cap = vk_to_keycap_name(vk);
        if entry.normal == target {
            return Some(cap);
        }
        if entry.shift == target {
            return Some(format!("Shift+{}", cap));
        }
        if entry.altgr.as_deref() == Some(target) {
            return Some(format!("AltGr+{}", cap));
        }
    }
    None
}

/// Resolves the physical keystrokes needed to type `conjunct` in a given `LayoutDefinition`.
pub fn format_key_sequence_for_layout(layout: &LayoutDefinition, conjunct: &str) -> String {
    // Check if the layout provides a direct shortcut entry in `juks`.
    let has_direct_juk = layout.juks.iter().any(|j| j.out == conjunct);
    let mut steps = Vec::new();
    for ch in conjunct.chars() {
        let mut buf = [0u8; 4];
        let s = ch.encode_utf8(&mut buf);
        if let Some(k) = find_key_for_char(layout, s) {
            steps.push(k);
        } else if ch == '\u{09DC}' {
            // ড় -> ড + ় fallback
            if let (Some(k1), Some(k2)) = (
                find_key_for_char(layout, "\u{09A1}"),
                find_key_for_char(layout, "\u{09BC}"),
            ) {
                steps.push(k1);
                steps.push(k2);
            } else {
                steps.push(s.to_string());
            }
        } else if ch == '\u{200D}' {
            steps.push("ZWJ".to_string());
        } else {
            steps.push(s.to_string());
        }
    }
    let joined = steps.join(" + ");
    if has_direct_juk {
        format!("{} (Juk shortcut)", joined)
    } else {
        joined
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout::LayoutRegistry;

    #[test]
    fn test_catalog_and_filter() {
        assert!(juktoborno_catalog().len() >= 50);
        let hits = filter_juktobornos("ক্ষ");
        assert!(hits.iter().any(|e| e.conjunct == "ক্ষ"));

        let hits_phonetic = filter_juktobornos("gyan");
        assert!(hits_phonetic.iter().any(|e| e.conjunct == "জ্ঞ"));

        assert!(symbol_palette().len() >= 30);
        let taka = filter_symbols(Some(SymbolCategory::BanglaCurrency), "taka");
        assert_eq!(taka.len(), 1);
        assert_eq!(taka[0].glyph, "৳");
    }

    #[test]
    fn test_format_key_sequence_for_unijoy_and_probhat() {
        let layouts = LayoutRegistry::builtin_unicode_layouts();
        let unijoy = layouts
            .iter()
            .find(|l| l.metadata.id == "unijoy")
            .expect("unijoy layout");
        let seq_ksho = format_key_sequence_for_layout(unijoy, "ক্ষ");
        // In Unijoy: ক = J, ্ (hasanta) = G, ষ = Shift+N
        assert_eq!(seq_ksho, "J + G + Shift+N");

        let probhat = layouts
            .iter()
            .find(|l| l.metadata.id == "probhat")
            .expect("probhat layout");
        let seq_tr = format_key_sequence_for_layout(probhat, "ত্র");
        assert!(seq_tr.contains('+'));
        assert!(!seq_tr.is_empty());
    }
}
