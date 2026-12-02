# Privacy Policy — Bornomala (বর্ণমালা)

**Effective Date:** December 2, 2026  
**Publisher:** Ruposhi Open Labs (Ryan Shelby)  
**Repository:** https://github.com/RuposhiOpenLabs/bornomala  
**Contact:** ryn@disr.it  
**License:** GNU General Public License v3.0 or later (GPL-3.0-or-later)

---

## English Summary

Bornomala is a 100% offline, open-source Bangla typing suite and text converter. We do **not** collect, store, sell, or transmit your personal data or keystrokes.

1. **Zero Keystroke Logging:** Keyboard hooks (`WH_KEYBOARD_LL` / `WH_MOUSE_LL`) and the Windows Text Services Framework (TSF) engine process key events exclusively in volatile local memory to translate keystrokes into Bangla or English text. No typed text, clipboard content, or passwords are ever logged to disk or sent over the network.
2. **Zero Telemetry or Tracking:** Bornomala contains no analytics SDKs, advertising libraries, crash uploaders, accounts, or license telemetry.
3. **On-Device Storage Only:** Settings (`settings.json`), custom rules/snippets, and adaptive Smart Phonetic Word Learning data (`BORNMEM2` encrypted local memory) remain strictly inside your local Windows user profile (`%APPDATA%\Bornomala`) and can be cleared anytime from Settings.
4. **Network Access & Update Checks:**
   - **Microsoft Store (MSIX) Version:** Makes **zero network connections** (in-app GitHub self-update checks are disabled because updates are delivered through the Microsoft Store).
   - **Standalone / GitHub Installer Version:** Only contacts `api.github.com` / `github.com` when update checking is enabled (or manually triggered by clicking *Check for Updates*) to fetch public release metadata and verify SHA-256 checksums.

---

## বাংলা গোপনীয়তা নীতিমালা (গোপনীয়তা সুরক্ষা)

**বর্ণমালা (Bornomala)** একটি সম্পূর্ণ অফলাইন ও ওপেন সোর্স বাংলা টাইপিং এবং টেক্সট রূপান্তর সফটওয়্যার।

১. **কোনো কী-লগিং নেই:** বর্ণমালার কীবোর্ড হুক এবং TSF ইঞ্জিন কেবল আপনার ডিভাইসের র‍্যামে (memory) তাৎক্ষণিকভাবে কী-স্ট্রোক অনুবাদ করে। কোনো টাইপ করা লেখা, পাসওয়ার্ড বা ক্লিপবোর্ডের তথ্য কখনোই সংরক্ষণ বা ইন্টারনেটে পাঠানো হয় না।  
২. **কোনো টেলিমেট্রি বা বিজ্ঞাপন নেই:** অ্যাপটিতে কোনো ট্র্যাকিং, অ্যানালিটিক্স বা অ্যাকাউন্ট লগইন নেই।  
৩. **স্থানীয় কনফিগারেশন:** আপনার সেটিংস ও স্মার্ট ফোনেটিক শব্দ স্মৃতি কেবল আপনার কম্পিউটারের নিজস্ব ফোল্ডারে (`%APPDATA%\Bornomala`) সংরক্ষিত থাকে এবং সেটিংস থেকে যেকোনো সময় মুছে ফেলা যায়।  
৪. **ইন্টারনেট ব্যবহার:** **Microsoft Store (MSIX)** সংস্করণ কোনো ধরনের নেটওয়ার্ক কল করে না (আপডেট সরাসরি Microsoft Store থেকে আসে)। স্ট্যান্ডঅ্যালোন GitHub সংস্করণ কেবল ব্যবহারকারীর সম্মতিতে সর্বশেষ ভার্সন পরীক্ষা করতে GitHub Releases-এর সাথে যোগাযোগ করে।
