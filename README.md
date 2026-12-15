# My Nature Observations

**A quiet place for the moments you find outdoors.**

My Nature Observations (MNO) is a personal nature journal. Write about places and days outside, keep photographs and weather with your notes, and record birds you have seen. It is designed to feel calm and personal, without social feeds, public profiles or popularity scores.

MNO is free and open-source software under the MIT License. Your journal is stored locally on your computer, and you remain in control of your information.

## Officially supported reference environments

The official downloads are published through [GitHub Releases](https://github.com/MyNatureObservations/my-nature-observations/releases). MNO 1.0.0 supports these verified reference environments:

| Platform | Reference environment | Architecture | Package |
|---|---|---|---|
| macOS | 27.2.1 | Apple Silicon arm64 | DMG |
| Windows | Windows 11 26H2, build 26300.9974 | x64 | NSIS installer |
| Ubuntu | 26.04.1 LTS | amd64 | DEB |
| Fedora | 45 | x86_64 | RPM |

These are the environments verified for official support. Community builds for other systems are welcome, but are not covered by this support commitment.

Download the package matching your system from GitHub Releases. Each release provides SHA-256 checksums. Compare the downloaded file with its published checksum before opening it.

- macOS: `shasum -a 256 <downloaded-file>`
- Windows PowerShell: `Get-FileHash <downloaded-file> -Algorithm SHA256`
- Ubuntu and Fedora: `sha256sum <downloaded-file>`

### Installation and operating-system warnings

Open the DMG on macOS, move My Nature Observations to Applications, eject the disk image, then start the app from Applications. The app is ad hoc signed and is not notarized by Apple. Gatekeeper may show a warning. Only proceed if the download came from this project's GitHub Releases page and its checksum matches. Follow Apple's app-specific Privacy & Security instructions if needed. Do not disable Gatekeeper globally. If macOS reports malware or damage, stop and report it.

On Windows, run the NSIS installer and review the publisher/security prompts. The installer is unsigned, so SmartScreen may show a warning. Verify the checksum and source before deciding whether to continue. Do not bypass an organization’s security policy.

On Ubuntu, install the DEB using the normal Ubuntu package installer or `apt`. On Fedora, install the RPM using the normal Fedora package installer or `dnf`. These packages use the project's existing Linux packaging approach.

## Your journal and photographs

Journal data is stored locally in the application's data directory. MNO does not send journal text to social networks. Some optional features use network services: map tiles come from OpenStreetMap, optional weather retrieval uses Open-Meteo, and eBird import connects to eBird. These features require an internet connection and share only the information needed for that request.

Photographs you attach to entries remain files on your computer. MNO stores their original paths and uses a preview in the journal. MNO does not modify or delete your original photographs. MNO archives do not include external original photo files under the current archive format. Back up those photographs separately. Stored paths may reveal local folder names if you share journal data.

## Back up, restore and move journal data

Create a backup before upgrading MNO or making a major change. Keep the backup until you have opened the updated journal and confirmed your entries are present.

A **Backup** is a safety copy intended for restoring a journal. **Open Export** creates a portable export for viewing or moving journal content. **Open Import** imports an Open Export into MNO. Restore and Open Import replace the current journal contents. They do not merge two journals. Read the in-app confirmation carefully and keep a separate backup before continuing. Some platform-specific archive formats are not supported by every Restore path. Consult the release notes and in-app compatibility message for the selected file.

When a replacement requires a restart, follow MNO's instructions and reopen the app normally to verify the journal. Do not remove recovery files manually.

Supported earlier journals use MNO's existing database migration path. Public preview versions were not each re-tested as separate packages. Keep your backup until you have confirmed the upgraded journal.

## Removing the application

Uninstalling the application removes the app using the platform's normal procedure. Journal data is stored separately and may remain on the device. Do not delete the MNO application data directory unless you deliberately intend to remove your journal. Keep separate backups of journal data and original photographs.

## First stable release

MNO 1.0.0 is the first stable public release. See the [English release notes](docs/releases/1.0.0-en.md) and [Swedish release notes](docs/releases/1.0.0-sv.md) for what is included and known limits.

---

# My Nature Observations (svenska)

**En stillsam plats för naturens små ögonblick.**

My Nature Observations (MNO) är en personlig naturdagbok. Skriv om platser och dagar utomhus, samla fotografier och väder med dina anteckningar och registrera fåglar du har sett. MNO ska kännas lugnt och personligt, utan sociala flöden, offentliga profiler eller popularitetssiffror.

MNO är gratis programvara med öppen källkod under MIT-licensen. Din dagbok sparas lokalt på din dator, och du har kontroll över din information.

## Officiellt verifierade referensmiljöer

Officiella paket publiceras via [GitHub Releases](https://github.com/MyNatureObservations/my-nature-observations/releases). MNO 1.0.0 stöder följande verifierade referensmiljöer:

| Plattform | Referensmiljö | Arkitektur | Paket |
|---|---|---|---|
| macOS | 27.2.1 | Apple Silicon arm64 | DMG |
| Windows | Windows 11 26H2, build 26300.9974 | x64 | NSIS-installationsprogram |
| Ubuntu | 26.04.1 LTS | amd64 | DEB |
| Fedora | 45 | x86_64 | RPM |

Detta är miljöerna som omfattas av det officiella supportåtagandet. Egna byggen för andra system är välkomna, men ingår inte i supportåtagandet.

Hämta paketet som passar ditt system från GitHub Releases. Varje release innehåller SHA-256-kontrollsummor. Jämför den hämtade filen med den publicerade kontrollsumman innan du öppnar den.

- macOS: `shasum -a 256 <hämtad-fil>`
- Windows PowerShell: `Get-FileHash <hämtad-fil> -Algorithm SHA256`
- Ubuntu och Fedora: `sha256sum <hämtad-fil>`

### Installation och operativsystemets säkerhetsvarningar

Öppna DMG-filen i macOS, flytta My Nature Observations till Program, mata ut skivavbilden och starta sedan appen från Program. Appen är ad hoc-signerad och inte notariserad av Apple. Gatekeeper kan visa en varning. Fortsätt bara om filen kommer från projektets GitHub Releases och kontrollsumman stämmer. Följ Apples anvisningar under Integritet och säkerhet för den enskilda appen om det behövs. Stäng inte av Gatekeeper globalt. Om macOS varnar för skadlig programvara eller att appen är skadad ska du avbryta och rapportera det.

I Windows startar du NSIS-installationsprogrammet och granskar säkerhetsmeddelandena. Installationsprogrammet är osignerat, så SmartScreen kan visa en varning. Kontrollera kontrollsumman och källan innan du beslutar om du vill fortsätta. Kringgå inte organisationens säkerhetspolicy.

I Ubuntu installerar du DEB-paketet med Ubuntus vanliga pakethanterare eller `apt`. I Fedora använder du den vanliga pakethanteraren eller `dnf`. Paketen följer projektets befintliga Linux-paketering.

## Din dagbok och dina fotografier

Dagboken sparas lokalt i appens datakatalog. MNO skickar inte dagbokstext till sociala nätverk. Vissa valfria funktioner använder nätverkstjänster: kartbilder hämtas från OpenStreetMap, valfri väderhämtning använder Open-Meteo och eBird-import ansluter till eBird. Funktionerna kräver internet och delar endast den information som behövs för respektive begäran.

Fotografier som du bifogar förblir filer på din dator. MNO sparar deras ursprungliga sökvägar och använder en förhandsvisning i dagboken. MNO ändrar eller raderar inte originalfotografierna. Enligt det nuvarande arkivformatet följer externa originalfiler inte med i MNO-arkiv. Säkerhetskopiera fotografierna separat. Sparade sökvägar kan avslöja lokala mappnamn om du delar dagboksdata.

## Säkerhetskopiera, återställa och flytta dagboken

Skapa en säkerhetskopia innan du uppgraderar MNO eller gör en större ändring. Behåll kopian tills du har öppnat den uppdaterade dagboken och kontrollerat att dina anteckningar finns kvar.

En **säkerhetskopia** är till för att återställa en dagbok. **Open Export** skapar en portabel export för att läsa eller flytta dagboksinnehåll. **Open Import** importerar en Open Export i MNO. Restore och Open Import ersätter innehållet i den aktuella dagboken. De slår inte samman två dagböcker. Läs bekräftelsen i appen noga och behåll en separat säkerhetskopia innan du fortsätter. Alla plattformars Restore-väg stöder inte alla arkivformat. Se versionsinformationen och appens kompatibilitetsmeddelande för den valda filen.

Om ett byte kräver omstart följer du appens instruktioner och startar sedan appen normalt för att kontrollera dagboken. Ta inte bort återställningsfiler manuellt.

Tidigare dagböcker som stöds följer MNO:s befintliga databasuppgradering. Varje offentlig förhandsversion har inte testats på nytt som separat paket. Behåll säkerhetskopian tills du har kontrollerat den uppgraderade dagboken.

## Avinstallera appen

Avinstallation tar bort appen enligt plattformens vanliga metod. Dagboksdata sparas separat och kan finnas kvar på datorn. Radera inte MNO:s datakatalog om du inte avsiktligt vill ta bort dagboken. Behåll separata säkerhetskopior av dagboksdata och originalfotografier.

## Första stabila versionen

MNO 1.0.0 är den första stabila offentliga versionen. Läs [versionsinformationen på svenska](docs/releases/1.0.0-sv.md) och på [engelska](docs/releases/1.0.0-en.md) om innehåll och kända begränsningar.
