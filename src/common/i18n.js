// App languages: id (Indonesian), en (English), zh (Chinese).
// The choice is kept in storage; Indonesian is the default.
import storage from '@system.storage'
import { appOf, saveSetting } from './settings.js'

export const LANGUAGES = [
  { code: 'id', label: 'Indonesia' },
  { code: 'en', label: 'English' },
  { code: 'zh', label: '中文' }
]

// Every page is built on its own, and storage answers only after a page's
// first frame, which would then show in Indonesian. So the language is also
// kept on the app (app.ux), shared by all pages: a page that passes itself
// gets it at once, in time for its first frame. A language sent from the phone
// replaces it.
function languageOf(app) {
  if (!app) return ''
  const sent = app.languageFromPhone && app.languageFromPhone()
  if (sent) app.language = sent
  return STRINGS[app.language] ? app.language : ''
}

// The language the app already knows, or Indonesian before it has read
// storage. For pages that wait on several loaders before their first
// complete frame.
export function knownLanguage(page) {
  return languageOf(appOf(page)) || 'id'
}

export function loadLanguage(cb, page) {
  const app = page ? appOf(page) : null
  const known = languageOf(app)
  if (known) {
    cb(known)
    return
  }
  storage.get({
    key: 'language',
    default: 'id',
    success: (data) => {
      const lang = STRINGS[data] ? data : 'id'
      if (app) app.language = lang
      cb(lang)
    },
    fail: () => cb('id')
  })
}

export function saveLanguage(code, page) {
  saveSetting('language', code, page)
  const app = page ? appOf(page) : null
  // Drops one sent from the phone earlier, which this choice replaces
  languageOf(app)
  if (app) app.language = code
}

// Script the dhikr and dua texts are shown in: 'latin' (default) or 'arabic'
export const SCRIPTS = ['latin', 'arabic']

export function loadScript(cb) {
  storage.get({
    key: 'script',
    default: 'latin',
    success: (data) => cb(SCRIPTS.indexOf(data) >= 0 ? data : 'latin'),
    fail: () => cb('latin')
  })
}

export function saveScript(code, page) {
  saveSetting('script', code, page)
}

export const STRINGS = {
  id: {
    islam: 'Islam',
    settings: 'Pengaturan',
    general: 'Umum',
    holidays: 'Hari Besar Islam',
    countdown: 'Hitung Hari',
    calendar: 'Kalender',
    score: 'Papan Skor',
    counters: 'Penghitung',
    noCounters: 'Belum ada penghitung',
    tapToRename: 'Ketuk untuk ganti nama',
    counterLabels: { guests: 'Tamu', people: 'Orang', items: 'Barang', laps: 'Putaran', reps: 'Repetisi', other: 'Lainnya' },
    calculator: 'Kalkulator',
    calcError: 'Error',
    decimal: ',',
    storage: 'Penyimpanan',
    storageFree: 'tersisa',
    battery: 'Baterai',
    charging: 'Sedang mengisi daya',
    notCharging: 'Tidak mengisi daya',
    model: 'Model',
    system: 'Sistem',
    platform: 'Versi platform',
    screen: 'Layar',
    undo: 'Batal',
    sure: 'Yakin?',
    scoreModes: { points: 'Poin', badminton: 'Badminton', tennis: 'Padel / Tenis' },
    games: 'Gim',
    wins: 'Menang!',
    legendHoliday: 'Hari besar Islam',
    legendFast: 'Puasa sunnah / Ramadhan',
    legendForbidden: 'Dilarang puasa',
    weekdaysShort: ['M', 'S', 'S', 'R', 'K', 'J', 'S'],
    add: 'Tambah',
    save: 'Simpan',
    remove: 'Hapus',
    daysLeft: 'hari lagi',
    daysAgo: 'hari lalu',
    isToday: 'Hari ini',
    empty: 'Belum ada tanggal',
    labelField: 'Nama',
    dayField: 'Tanggal',
    monthField: 'Bulan',
    yearField: 'Tahun',
    repeatField: 'Ulang',
    repeats: { none: 'Sekali', monthly: 'Tiap bulan', yearly: 'Tiap tahun' },
    labels: {
      birthday: 'Ulang tahun',
      anniversary: 'Pernikahan',
      payday: 'Gajian',
      holiday: 'Liburan',
      exam: 'Ujian',
      event: 'Acara',
      other: 'Lainnya'
    },
    holidayNames: {
      islamicNewYear: 'Tahun Baru Islam',
      ashura: 'Hari Asyura',
      mawlid: 'Maulid Nabi',
      isra: "Isra Mi'raj",
      ramadan: 'Awal Ramadhan',
      eidFitr: 'Idul Fitri',
      arafah: 'Hari Arafah',
      eidAdha: 'Idul Adha'
    },
    today: 'Hari Ini',
    clock: 'Jam',
    shortcuts: 'Pintasan',
    dhikr: 'Dzikir Sholat',
    morningevening: 'Dzikir Pagi Petang',
    dhikrMorning: 'Dzikir Pagi',
    dhikrEvening: 'Dzikir Petang',
    morning: 'Pagi',
    evening: 'Petang',
    morningTime: 'Subuh – terbit matahari',
    eveningTime: 'Ashar – terbenam matahari',
    todayLabel: 'Hari ini',
    tomorrowLabel: 'Besok',
    fasting: 'Puasa',
    done: 'Selesai',
    repeat: 'Ulangi',
    next: 'Lanjut',
    previous: 'Sebelumnya',
    fasts: {
      ramadan: 'Puasa Ramadhan',
      monday: 'Puasa Senin',
      thursday: 'Puasa Kamis',
      ayyamulBidh: 'Ayyamul Bidh',
      arafah: 'Puasa Arafah',
      tasua: "Puasa Tasu'a",
      ashura: 'Puasa Asyura',
      shawwal: 'Puasa Syawal',
      eid: 'Hari raya, dilarang puasa',
      tashriq: 'Hari Tasyrik, dilarang puasa',
      none: 'Tidak ada puasa sunnah'
    },
    about: 'Tentang',
    version: 'Versi',
    description: 'Aplikasi tambahan untuk Xiaomi Smart Band dan jam Xiaomi. Proyek komunitas, bukan produk resmi Xiaomi.',
    license: 'Lisensi',
    sources: 'Sumber',
    sourcePrayer: 'Metode Kemenag RI, atau metode pilihan',
    sourceHijri: 'Hisab urfi (tabular)',
    quranText: "Teks Al-Qur'an",
    language: 'Bahasa',
    script: 'Teks dzikir & doa',
    scripts: { latin: 'Latin', arabic: 'Arab' },
    clockFormat: 'Format jam',
    clockFormats: { '24h': '24 jam', '12h': '12 jam' },
    periods: ['AM', 'PM'],
    clockScreen: 'Layar Jam',
    clockScreens: { auto: 'Otomatis', on: 'Nyala terus' },
    clockTheme: 'Tema Jam',
    clockThemes: { green: 'Hijau', blue: 'Biru', gold: 'Emas', purple: 'Ungu', rose: 'Pink', mono: 'Monokrom' },
    prayer: 'Jadwal Sholat',
    tasbih: 'Tasbih',
    hijri: 'Hijriah',
    asmaulhusna: 'Asmaul Husna',
    duas: 'Doa-doa Nabi',
    narrated: 'HR.',
    umrah: 'Panduan Umrah',
    qibla: 'Arah Kiblat',
    cardinals: ['U', 'T', 'S', 'B'],
    compassPoints: ['Utara', 'Timur Laut', 'Timur', 'Tenggara', 'Selatan', 'Barat Daya', 'Barat', 'Barat Laut'],
    fromNorth: 'dari Utara',
    toMakkah: '{km} km ke Makkah',
    thousands: '.',
    qiblaHintNorth: 'Hadapkan huruf U ke arah Utara, Ka\'bah menunjukkan kiblat',
    qiblaHintTurn: 'Putar badan sampai Ka\'bah di atas',
    qiblaHintSun: 'Arahkan bulatan kuning ke matahari, Ka\'bah menunjukkan kiblat',
    qiblaCalibrate: 'Kompas belum akurat, gerakkan tangan membentuk angka 8',
    sunOverKaaba: 'Rashdul Qiblat',
    sunOverKaabaNote: 'Matahari tepat di atas Ka\'bah: menghadap matahari = menghadap kiblat',
    source: 'Sumber',
    countRounds: 'Hitung Putaran',
    thawaf: 'Thawaf',
    sai: "Sa'i",
    shafa: 'Shafa',
    marwah: 'Marwah',
    ramlHint: 'Pria: raml (jalan cepat, langkah pendek)',
    walkHint: 'Jalan biasa',
    jogHint: 'Pria berlari kecil di antara tanda hijau',
    thawafDone: 'Tutup pundak kanan, lalu shalat 2 rakaat',
    saiDone: 'Berakhir di Marwah, lalu tahallul',
    prayers: {
      imsak: 'Imsak',
      fajr: 'Subuh',
      sunrise: 'Terbit',
      dhuhr: 'Dzuhur',
      asr: 'Ashar',
      maghrib: 'Maghrib',
      isha: 'Isya'
    },
    prayerTimeNow: 'Masuk waktu {name}',
    prayerArrived: 'Masuk waktu',
    iftar: 'Berbuka',
    jumuah: 'Jumat',
    jumuahPrayer: 'Sholat Jumat',
    alKahf: 'Hari Jumat: sunnah membaca Al-Kahfi',
    sunnahTimes: 'Sholat Sunnah',
    dhuha: 'Dhuha',
    lastThird: 'Sepertiga malam',
    notAllowed: 'Waktu Terlarang',
    afterFajr: 'Setelah sholat Subuh',
    zenith: 'Matahari tepat di atas',
    afterAsr: 'Setelah sholat Ashar',
    until: 'sampai {time}',
    in: 'dalam',
    city: 'Kota',
    fromPhone: 'Dari HP',
    locationSet: 'Lokasi dari HP: {name}',
    settingsSet: 'Pengaturan dari HP disimpan',
    calcMethod: 'Metode perhitungan',
    calcMethods: {
      kemenag: 'Kemenag RI · Indonesia',
      jakim: 'JAKIM · Malaysia',
      mwl: 'Liga Muslim Dunia',
      ummalqura: 'Umm al-Qura · Makkah',
      isna: 'ISNA · Amerika Utara'
    },
    asrMethod: 'Waktu Asar',
    asrMethods: { shafii: "Syafi'i, Maliki, Hanbali", hanafi: 'Hanafi' },
    hourUnit: 'j',
    minuteUnit: 'm',
    secondUnit: 'd',
    target: 'Target',
    reset: 'Reset',
    round: 'Putaran',
    day: 'hari',
    hijriNote: 'Koreksi jika beda dengan Kemenag',
    weekdays: ['Minggu', 'Senin', 'Selasa', 'Rabu', 'Kamis', 'Jumat', 'Sabtu'],
    months: ['Jan', 'Feb', 'Mar', 'Apr', 'Mei', 'Jun', 'Jul', 'Agu', 'Sep', 'Okt', 'Nov', 'Des'],
    hijriMonths: [
      'Muharram', 'Safar', "Rabi'ul Awal", "Rabi'ul Akhir", 'Jumadil Awal', 'Jumadil Akhir',
      'Rajab', "Sya'ban", 'Ramadhan', 'Syawal', "Dzulqa'dah", 'Dzulhijjah'
    ]
  },
  en: {
    islam: 'Islam',
    settings: 'Settings',
    general: 'General',
    holidays: 'Islamic Holidays',
    countdown: 'Day Counter',
    calendar: 'Calendar',
    score: 'Scoreboard',
    counters: 'Counter',
    noCounters: 'No counters yet',
    tapToRename: 'Tap to change name',
    counterLabels: { guests: 'Guests', people: 'People', items: 'Items', laps: 'Laps', reps: 'Reps', other: 'Other' },
    calculator: 'Calculator',
    calcError: 'Error',
    decimal: '.',
    storage: 'Storage',
    storageFree: 'free',
    battery: 'Battery',
    charging: 'Charging',
    notCharging: 'Not charging',
    model: 'Model',
    system: 'System',
    platform: 'Platform version',
    screen: 'Screen',
    undo: 'Undo',
    sure: 'Sure?',
    scoreModes: { points: 'Points', badminton: 'Badminton', tennis: 'Padel / Tennis' },
    games: 'Games',
    wins: 'Wins!',
    legendHoliday: 'Islamic holiday',
    legendFast: 'Sunnah / Ramadan fast',
    legendForbidden: 'Fasting not allowed',
    weekdaysShort: ['S', 'M', 'T', 'W', 'T', 'F', 'S'],
    add: 'Add',
    save: 'Save',
    remove: 'Delete',
    daysLeft: 'days left',
    daysAgo: 'days ago',
    isToday: 'Today',
    empty: 'No dates yet',
    labelField: 'Label',
    dayField: 'Day',
    monthField: 'Month',
    yearField: 'Year',
    repeatField: 'Repeat',
    repeats: { none: 'Once', monthly: 'Monthly', yearly: 'Yearly' },
    labels: {
      birthday: 'Birthday',
      anniversary: 'Anniversary',
      payday: 'Payday',
      holiday: 'Holiday',
      exam: 'Exam',
      event: 'Event',
      other: 'Other'
    },
    holidayNames: {
      islamicNewYear: 'Islamic New Year',
      ashura: 'Ashura',
      mawlid: 'Mawlid an-Nabi',
      isra: "Isra and Mi'raj",
      ramadan: 'Start of Ramadan',
      eidFitr: 'Eid al-Fitr',
      arafah: 'Day of Arafah',
      eidAdha: 'Eid al-Adha'
    },
    today: 'Today',
    clock: 'Clock',
    shortcuts: 'Shortcuts',
    dhikr: 'Post-prayer Dhikr',
    morningevening: 'Morning & Evening Dhikr',
    dhikrMorning: 'Morning Dhikr',
    dhikrEvening: 'Evening Dhikr',
    morning: 'Morning',
    evening: 'Evening',
    morningTime: 'Fajr – sunrise',
    eveningTime: 'Asr – sunset',
    todayLabel: 'Today',
    tomorrowLabel: 'Tomorrow',
    fasting: 'Fasting',
    done: 'Done',
    repeat: 'Repeat',
    next: 'Next',
    previous: 'Previous',
    fasts: {
      ramadan: 'Ramadan fast',
      monday: 'Monday fast',
      thursday: 'Thursday fast',
      ayyamulBidh: 'Ayyamul Bidh (White Days)',
      arafah: 'Arafah fast',
      tasua: "Tasu'a fast",
      ashura: 'Ashura fast',
      shawwal: 'Shawwal fast',
      eid: 'Eid: fasting not allowed',
      tashriq: 'Tashriq: fasting not allowed',
      none: 'No sunnah fast'
    },
    about: 'About',
    version: 'Version',
    description: 'Extra apps for Xiaomi Smart Band and Xiaomi watches. A community project, not an official Xiaomi product.',
    license: 'License',
    sources: 'Sources',
    sourcePrayer: 'Kemenag (Indonesia) method, or the one chosen',
    sourceHijri: 'Tabular calendar',
    quranText: 'Quran text',
    language: 'Language',
    script: 'Dhikr & dua text',
    scripts: { latin: 'Latin', arabic: 'Arabic' },
    clockFormat: 'Time format',
    clockFormats: { '24h': '24-hour', '12h': '12-hour' },
    periods: ['AM', 'PM'],
    clockScreen: 'Clock screen',
    clockScreens: { auto: 'Auto', on: 'Always on' },
    clockTheme: 'Clock theme',
    clockThemes: { green: 'Green', blue: 'Blue', gold: 'Gold', purple: 'Purple', rose: 'Rose', mono: 'Mono' },
    prayer: 'Prayer Times',
    tasbih: 'Tasbih',
    hijri: 'Hijri Date',
    asmaulhusna: 'Asmaul Husna',
    duas: "Prophet's Duas",
    narrated: 'Narrated by',
    umrah: 'Umrah Guide',
    qibla: 'Qibla',
    cardinals: ['N', 'E', 'S', 'W'],
    compassPoints: ['North', 'Northeast', 'East', 'Southeast', 'South', 'Southwest', 'West', 'Northwest'],
    fromNorth: 'from North',
    toMakkah: '{km} km to Makkah',
    thousands: ',',
    qiblaHintNorth: 'Point the N toward north, the Kaaba shows the Qibla',
    qiblaHintTurn: 'Turn until the Kaaba is at the top',
    qiblaHintSun: 'Point the yellow dot at the sun, the Kaaba shows the Qibla',
    qiblaCalibrate: 'Compass not accurate yet, move your wrist in a figure 8',
    sunOverKaaba: 'Sun over the Kaaba',
    sunOverKaabaNote: 'Facing the sun at these times is facing the Qibla',
    source: 'Source',
    countRounds: 'Count Rounds',
    thawaf: 'Tawaf',
    sai: "Sa'i",
    shafa: 'Safa',
    marwah: 'Marwah',
    ramlHint: 'Men: raml (brisk, short steps)',
    walkHint: 'Walk normally',
    jogHint: 'Men jog between the green markers',
    thawafDone: 'Cover the right shoulder, then pray 2 rakaat',
    saiDone: 'Ends at Marwah, then tahallul',
    prayers: {
      imsak: 'Imsak',
      fajr: 'Fajr',
      sunrise: 'Sunrise',
      dhuhr: 'Dhuhr',
      asr: 'Asr',
      maghrib: 'Maghrib',
      isha: 'Isha'
    },
    prayerTimeNow: "It's {name} time",
    prayerArrived: "It's time",
    iftar: 'Iftar',
    jumuah: "Jumu'ah",
    jumuahPrayer: "Jumu'ah prayer",
    alKahf: 'Friday: reciting Surah Al-Kahf is sunnah',
    sunnahTimes: 'Sunnah Prayers',
    dhuha: 'Duha',
    lastThird: 'Last third of night',
    notAllowed: 'Forbidden Times',
    afterFajr: 'After Fajr prayer',
    zenith: 'Sun at its zenith',
    afterAsr: 'After Asr prayer',
    until: 'until {time}',
    in: 'in',
    city: 'City',
    fromPhone: 'From phone',
    locationSet: 'Location from phone: {name}',
    settingsSet: 'Settings from phone saved',
    calcMethod: 'Calculation method',
    calcMethods: {
      kemenag: 'Kemenag · Indonesia',
      jakim: 'JAKIM · Malaysia',
      mwl: 'Muslim World League',
      ummalqura: 'Umm al-Qura · Makkah',
      isna: 'ISNA · North America'
    },
    asrMethod: 'Asr time',
    asrMethods: { shafii: "Shafi'i, Maliki, Hanbali", hanafi: 'Hanafi' },
    hourUnit: 'h',
    minuteUnit: 'm',
    secondUnit: 's',
    target: 'Target',
    reset: 'Reset',
    round: 'Round',
    day: 'day',
    hijriNote: 'Adjust if it differs from your local calendar',
    weekdays: ['Sunday', 'Monday', 'Tuesday', 'Wednesday', 'Thursday', 'Friday', 'Saturday'],
    months: ['Jan', 'Feb', 'Mar', 'Apr', 'May', 'Jun', 'Jul', 'Aug', 'Sep', 'Oct', 'Nov', 'Dec'],
    hijriMonths: [
      'Muharram', 'Safar', "Rabi' al-Awwal", "Rabi' al-Thani", 'Jumada al-Ula', 'Jumada al-Akhirah',
      'Rajab', "Sha'ban", 'Ramadan', 'Shawwal', "Dhu al-Qa'dah", 'Dhu al-Hijjah'
    ]
  },
  zh: {
    islam: '伊斯兰',
    general: '通用',
    holidays: '伊斯兰节日',
    countdown: '倒数日',
    calendar: '日历',
    score: '记分牌',
    counters: '计数器',
    noCounters: '还没有计数器',
    tapToRename: '点击更换名称',
    counterLabels: { guests: '客人', people: '人数', items: '物品', laps: '圈数', reps: '次数', other: '其他' },
    calculator: '计算器',
    calcError: '错误',
    decimal: '.',
    storage: '存储空间',
    storageFree: '可用',
    battery: '电池',
    charging: '正在充电',
    notCharging: '未充电',
    model: '型号',
    system: '系统',
    platform: '平台版本',
    screen: '屏幕',
    undo: '撤销',
    sure: '确定？',
    scoreModes: { points: '计分', badminton: '羽毛球', tennis: '网球/板式网球' },
    games: '局',
    wins: '获胜！',
    legendHoliday: '伊斯兰节日',
    legendFast: '副功斋 / 斋月',
    legendForbidden: '禁止封斋',
    weekdaysShort: ['日', '一', '二', '三', '四', '五', '六'],
    add: '添加',
    save: '保存',
    remove: '删除',
    daysLeft: '天后',
    daysAgo: '天前',
    isToday: '就是今天',
    empty: '暂无日期',
    labelField: '名称',
    dayField: '日',
    monthField: '月',
    yearField: '年',
    repeatField: '重复',
    repeats: { none: '一次', monthly: '每月', yearly: '每年' },
    labels: {
      birthday: '生日',
      anniversary: '纪念日',
      payday: '发薪日',
      holiday: '假期',
      exam: '考试',
      event: '活动',
      other: '其他'
    },
    holidayNames: {
      islamicNewYear: '伊斯兰新年',
      ashura: '阿舒拉日',
      mawlid: '圣纪节',
      isra: '登霄节',
      ramadan: '斋月开始',
      eidFitr: '开斋节',
      arafah: '阿拉法日',
      eidAdha: '古尔邦节'
    },
    today: '今日',
    clock: '时钟',
    shortcuts: '快捷方式',
    dhikr: '礼拜后记念',
    morningevening: '早晚记念',
    dhikrMorning: '早晨记念',
    dhikrEvening: '傍晚记念',
    morning: '早晨',
    evening: '傍晚',
    morningTime: '晨礼至日出',
    eveningTime: '晡礼至日落',
    todayLabel: '今天',
    tomorrowLabel: '明天',
    fasting: '斋戒',
    done: '完成',
    repeat: '重来',
    next: '下一步',
    previous: '上一步',
    fasts: {
      ramadan: '斋月斋戒',
      monday: '周一副功斋',
      thursday: '周四副功斋',
      ayyamulBidh: '白日斋（13–15日）',
      arafah: '阿拉法日斋',
      tasua: '塔苏阿日斋',
      ashura: '阿舒拉日斋',
      shawwal: '闪瓦鲁月六日斋',
      eid: '节日，禁止封斋',
      tashriq: '晒肉日，禁止封斋',
      none: '无副功斋'
    },
    settings: '设置',
    about: '关于',
    version: '版本',
    description: '小米手环和小米手表扩展应用。社区项目，非小米官方产品。',
    license: '许可证',
    sources: '来源',
    sourcePrayer: '印尼宗教部（Kemenag）算法，或所选方法',
    sourceHijri: '算术历法（tabular）',
    quranText: '古兰经经文',
    language: '语言',
    script: '记念与祈祷文字',
    scripts: { latin: '拉丁字母', arabic: '阿拉伯文' },
    clockFormat: '时间格式',
    clockFormats: { '24h': '24 小时制', '12h': '12 小时制' },
    periods: ['上午', '下午'],
    clockScreen: '时钟屏幕',
    clockScreens: { auto: '自动熄屏', on: '保持常亮' },
    clockTheme: '时钟主题',
    clockThemes: { green: '绿色', blue: '蓝色', gold: '金色', purple: '紫色', rose: '玫红', mono: '黑白' },
    prayer: '礼拜时间',
    tasbih: '赞珠',
    hijri: '伊斯兰历',
    asmaulhusna: '真主九十九尊名',
    duas: '先知的祈祷',
    narrated: '辑录：',
    umrah: '副朝指南',
    qibla: '朝向',
    cardinals: ['北', '东', '南', '西'],
    compassPoints: ['北', '东北', '东', '东南', '南', '西南', '西', '西北'],
    fromNorth: '自正北',
    toMakkah: '距麦加 {km} 公里',
    thousands: ',',
    qiblaHintNorth: '将“北”对准北方，天房即为朝向',
    qiblaHintTurn: '转动身体直到天房位于上方',
    qiblaHintSun: '将黄点对准太阳，天房即为朝向',
    qiblaCalibrate: '指南针不准，请手腕画8字校准',
    sunOverKaaba: '太阳直射天房',
    sunOverKaabaNote: '此时面向太阳即面向朝向',
    source: '来源',
    countRounds: '计数圈数',
    thawaf: '环绕天房',
    sai: '奔走',
    shafa: '赛法',
    marwah: '麦尔维',
    ramlHint: '男子：小步快走',
    walkHint: '正常行走',
    jogHint: '男子在绿色标志之间小跑',
    thawafDone: '遮盖右肩，然后礼两拜',
    saiDone: '在麦尔维结束，然后开戒',
    prayers: {
      imsak: '封斋',
      fajr: '晨礼',
      sunrise: '日出',
      dhuhr: '晌礼',
      asr: '晡礼',
      maghrib: '昏礼',
      isha: '宵礼'
    },
    prayerTimeNow: '{name}时间到了',
    prayerArrived: '时间到了',
    iftar: '开斋',
    jumuah: '主麻',
    jumuahPrayer: '主麻拜',
    alKahf: '主麻日：诵读山洞章是圣行',
    sunnahTimes: '副功拜',
    dhuha: '上午拜',
    lastThird: '夜晚最后三分之一',
    notAllowed: '禁止礼拜时间',
    afterFajr: '晨礼之后',
    zenith: '日当正午',
    afterAsr: '晡礼之后',
    until: '至 {time}',
    in: '还有',
    city: '城市',
    fromPhone: '来自手机',
    locationSet: '来自手机的位置：{name}',
    settingsSet: '已保存手机发来的设置',
    calcMethod: '计算方法',
    calcMethods: {
      kemenag: '印尼宗教部 · 印度尼西亚',
      jakim: 'JAKIM · 马来西亚',
      mwl: '世界穆斯林联盟',
      ummalqura: '乌姆古拉 · 麦加',
      isna: '北美伊斯兰协会'
    },
    asrMethod: '晡礼时间',
    asrMethods: { shafii: '沙斐仪、马立克、罕百里', hanafi: '哈乃斐' },
    hourUnit: '时',
    minuteUnit: '分',
    secondUnit: '秒',
    target: '目标',
    reset: '重置',
    round: '轮',
    day: '天',
    hijriNote: '如与当地历法不同请调整',
    weekdays: ['星期日', '星期一', '星期二', '星期三', '星期四', '星期五', '星期六'],
    months: ['1月', '2月', '3月', '4月', '5月', '6月', '7月', '8月', '9月', '10月', '11月', '12月'],
    hijriMonths: [
      '穆哈兰姆月', '色法尔月', '赖比尔·敖外鲁月', '赖比尔·阿色尼月', '主马达·敖外鲁月', '主马达·阿色尼月',
      '赖哲卜月', '舍尔邦月', '赖买丹月', '闪瓦鲁月', '都尔喀尔德月', '都尔黑哲月'
    ]
  }
}

// Short localized date, e.g. "Selasa, 20 Okt" / "Tuesday, 20 Oct" / "10月20日 星期二"
export function formatDate(t, date) {
  if (t === STRINGS.zh) return t.months[date.getMonth()] + date.getDate() + '日 ' + t.weekdays[date.getDay()]
  return t.weekdays[date.getDay()] + ', ' + date.getDate() + ' ' + t.months[date.getMonth()]
}

// Countdown text, e.g. "dalam 2j 05m 09d" / "in 2h 05m 09s" / "还有 2时 05分 09秒".
// Minutes and seconds are zero-padded so the text keeps its width while ticking.
export function formatDuration(t, seconds) {
  const pad = (n) => (n < 10 ? '0' : '') + n
  const h = Math.floor(seconds / 3600)
  const m = Math.floor(seconds / 60) % 60
  const s = seconds % 60
  const parts = [pad(m) + t.minuteUnit, pad(s) + t.secondUnit]
  if (h > 0) parts.unshift(h + t.hourUnit)
  return t.in + ' ' + parts.join(' ')
}

// "110 hari lagi" / "19 hari lalu" / "Hari ini"
export function formatDays(t, days) {
  if (days === 0) return t.isToday
  return Math.abs(days) + ' ' + (days > 0 ? t.daysLeft : t.daysAgo)
}

// "8 Feb 2027" / "2027年2月8日" style date
export function formatFullDate(t, date) {
  if (t === STRINGS.zh) return date.getFullYear() + '年' + t.months[date.getMonth()] + date.getDate() + '日'
  return date.getDate() + ' ' + t.months[date.getMonth()] + ' ' + date.getFullYear()
}
