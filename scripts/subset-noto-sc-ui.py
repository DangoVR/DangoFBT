#!/usr/bin/env python3
"""Subset NotoSansSC-UI[wght] reproducibly for DangoFBT.

Preserves the full `wght` 400..700 variable axis and lossless `gvar` deltas,
drops unused vertical layout tables and vertical OpenType features, and retains
all non-Han glyphs, all 30 i18n catalogs, GB2312 (6,763), Big5 Level 1 (5,401),
JIS X 0208 Level 1 (2,965), and the official 2013 Table of General Standard
Chinese Characters (8,105, Unicode Unihan `kTGHZ2013`).

Regenerate from the full upstream font preserved in git history:
    git show 0289bd5e:assets/fonts/NotoSansSC-UI[wght].woff2 > /tmp/NotoSansSC-UI-full.woff2
    python3 scripts/subset-noto-sc-ui.py --input /tmp/NotoSansSC-UI-full.woff2

Verify the currently bundled font without modifying files:
    python3 scripts/subset-noto-sc-ui.py --check
"""

from __future__ import annotations

import argparse
import sys
import zipfile
from pathlib import Path

from fontTools.subset import Options, Subsetter
from fontTools.ttLib import TTFont

REPO_ROOT = Path(__file__).resolve().parent.parent
DEFAULT_OUTPUT = REPO_ROOT / "assets" / "fonts" / "NotoSansSC-UI[wght].woff2"
HORIZONTAL_FEATURES = [
    "ccmp",
    "dlig",
    "fwid",
    "hwid",
    "liga",
    "locl",
    "pwid",
    "halt",
    "kern",
    "mark",
    "palt",
]

# Official 2013 Table of General Standard Chinese Characters (Unihan kTGHZ2013,
# 8,105 total) minus GB2312, Big5 Level 1, and JIS X 0208 Level 1 (1,386 extra).
TGHZ2013_EXTRA = (
    "㑇㑊㕮㘎㙍㙘㙦㛃㛚㛹㟃㠇㠓㤘㥄㧐㧑㧟㫰㬊㬎㬚㭎㭕㮾㰀㳇㳘㳚㴔㵐㶲㸆㸌㺄㻬㽏㿠䁖䂮䃅䃎䅟䌹䎃䎖䏝䏡䏲䐃䓖䓛䓨䓫䓬䗖䗛䗪䗴䜣䝙䢺䢼䣘"
    "䥽䦃䲟䲠䲢䴓䴔䴕䴖䴗䴘䴙䶮丏乂乸亶亸亹伈伣伭伾佁佖佸佽侁侂侘侴侹俍俙俫俶倓倕倞倧倴倻偁偓偡偰傃傉傒傕僔僰儦儴冏冔冮凓凘刬剅剕剟劄"
    "劼勍勔勚勠匜匼卬厖厾叆叇叕叚吽呇呣咇咉咍咡咥咺哃哢哱唝唵啫啰啴喆喤嗐嗞嘚嘡噀噇嚄嚚嚭囷圌圐圙圢圫圲坉坋坒坥坬坰坽垈垍垎垏垕垙垚垞"
    "垟垯垱垵垺垾垿埆埇埌埗埪埫埵堃堌堎堐堧堨堲堼堽堾塅塆塝塱墈墐墕墘墡墣壸夐夬奓奡妘妧妭姈姞姤姮姱姽娀娵婌婍婘婞婠婤婫婳婻婼媂媄媆媓"
    "媖媞媭媱嫄嫕嫚嫪嫭嫽嬛嬥嬿孅孖宧宬寁尨尪屃屼屾岊岞岠峂峃峗峘峛峣峧峱峿崀崄崌崒崚崟崡崶崿嵁嵅嵎嵖嵚嵲嶅嶍嶒嶓嶟嶦嶲巇帡帨幖幪庤庱"
    "庼廆廋廙弆弇弢弨弶弸彟彧徛忞忳忺恓恔悆悈悢悰惎惔惙惛愃愐愔愭慆慥慬慭憕憙憭憺戣戭扂扅扆扊扞扺扽抃抔拃拤挓挦捯捽掞揕揳搒摏摛摴摽擿"
    "攽敩斝斠斶旐旞旴旵旸旻旿昄昈昉昒昡昣昪昫昳昺昽晊晐晙晢晪晫晱暅暕暲暵暶暿曈曌朏朓朳朸杄杕杙杧杻枅枍枲枹柈柖柷栐栒栟栻桯桲桹梌梠梣"
    "梴梽梾梿棁棐棓棤棨棪棫棬棽椆椑椓椪椸楒楙楩楪榃榅榑榖榰槚槜槱橑橞橦檞櫆欂欸欻歅殣毌毐氿汈汋汧汫汭沄沇沚沨沺泂泃泇泙泚洈洑洓洘洢洣"
    "洨洭洴洺洿浉浐浕浛浟浡浭浰浲涄涍涐涘涢涴淏淜淟淯淴渟渰渼湉湑湜湝湴溁溇溍溚溞溠溦溵溹滃滆滉滍滘滧滪滫漈漋漖漦漴漷漹漻漼潏潖潩潵潽"
    "潾澂澛澥澪澭澼澽濋瀌瀍瀔瀱瀼灈炆炌炘炟炣烔烜烝烠烶烺烻焆焌焗焞煁煃煋煓煟煴熇熛熜熥熻燊燋燏燚爇爔爚爟牁牂牚牤牥牻犇犨狉狝猄猇猯猰"
    "猺獴玃玒玓玕玘玙玚玞玠玡玤玦玭玱玶玹玼玿珅珇珋珌珒珕珖珛珝珢珣珦珫珰珵珷珸珹珺珽琀琄琇琈琎琔琟琡琤琫琭琲瑀瑂瑃瑄瑅瑆瑑瑓瑔瑖瑝瑢"
    "瑧瑨瑬瑱璆璈璒璠璥璪璬璮璱璲瓀瓘瓻甗甡甪畖畤畬畯疁疍疐疭痓瘆癗癿皕皛皞皦皭盉盦盷眊眬睄睎瞫矞矰矻矼砄砆砫砮砵硁硊硍硔硙硚碃碈碏碨"
    "碶磏磜磡磹磻礌礵祃祊祋祎祏祲祼祾禋禒禔禘禛禤秬秾稌稑稙穄穙穜穟窅窊窎窣窸竑竘竫笯筀筜筤筥筦筶筼箓箖篯簃簉簕簝簠簰粿糒糵絜縠縢繄纮"
    "纴纻纼绖绤绹缊缐缞罍罶罽羑羓羕羖羱翀翂翃翈翙翚翛翯翷翾耇耏耤耰肸胈胠胣脟脿腒腘腨腯膙臑臜舠舥舲艅艎芃芠芼苉苾茀茋茓茝茽荁荄荓荖荙"
    "莙莝莿菂菉菍菼萚萣萳萹葖葰葴蒄蒟蒨蒱蒻蓂蓇蓏蓢蔃蔈蔊蕰薁薢薳薸薿藟藠藦藨蘘虒虓虤虷虸蚄蚆蚲蛃蜎蜐蝘蝲螠螣螱蟏蟫蠋衃衎衒衠袆袗袪袯"
    "裈裛褟褯襕襚襜襫觃觟觭觱觿訄訚詟讱讻诇诐谞谼豨豮貆赑赒赗赟赪趯跂跐跱跶踒踦踶蹅蹐蹚蹜蹢蹽蹾轪辀辌辒逴遆遹邘邠邨邲邽邿郈郚郤郪郿鄀"
    "鄃鄅鄌鄑鄚鄜鄠鄫酂酅酦酺醨醾鋆钖钘铏铚铻锜锧锳锽镃镈镋镕镚镠镮镴镵闿阇阘陎陑隃隩隺雱霅霨靬靰靸靺靽靿鞁鞡鞧鞨鞬鞮鞳韂韨颋颎颙飏飐"
    "飔飗饳饸饹饻馃馉馌馝馞馧驲骃骉骍骎骕骙骦髃髎髢髽鬒鬘鬶鬷魆魋鱽鱾鲀鲃鲉鲊鲌鲏鲖鲗鲘鲙鲝鲪鲬鲯鲹鲾鲿鳀鳁鳂鳈鳉鳑鳒鳚鳛鳠鳡鳣鳤鸤鸧"
    "鸮鸰鸻鸼鹀鹍鹐鹒鹔鹖鹙鹝鹟鹠鹡鹢鹮鹯鹲鹴麀麑麖黇黡鼒鼩鼫鼱齁齇齉龁龂龢鿍鿎鿏𠅤𠙶𠳐𡎚𡐓𣗋𣲗𣲘𣸣𤧛𤩽𤫉𥔲𥕢𥖨𥻗𦈡𦒍𦙶𦝼𦭜𦰡𧿹𨐈𨙸𨚕"
    "𨟠𨭉𨱇𨱏𨱑𨱔𨺙𩽾𩾃𩾌𪟝𪣻𪤗𪨰𪨶𪩘𪾢𫄧𫄨𫄷𫄸𫇭𫌀𫍣𫍯𫍲𫍽𫐄𫐐𫐓𫑡𫓧𫓯𫓶𫓹𫔍𫔎𫔶𫖮𫖯𫖳𫗧𫗴𫘜𫘝𫘦𫘧𫘨𫘪𫘬𫚕𫚖𫚭𫛭𫞩𫟅𫟦𫟹𫟼𫠆𫠊𫠜𫢸𫫇"
    "𫭟𫭢𫭼𫮃𫰛𫵷𫶇𫷷𫸩𬀩𬀪𬂩𬃊𬇕𬇙𬇹𬉼𬊈𬊤𬌗𬍛𬍡𬍤𬒈𬒔𬒗𬕂𬘓𬘘𬘡𬘩𬘫𬘬𬘭𬘯𬙂𬙊𬙋𬜬𬜯𬞟𬟁𬟽𬣙𬣞𬣡𬣳𬤇𬤊𬤝𬨂𬨎𬩽𬪩𬬩𬬭𬬮𬬱𬬸𬬹𬬻𬬿𬭁𬭊"
    "𬭎𬭚𬭛𬭤𬭩𬭬𬭯𬭳𬭶𬭸𬭼𬮱𬮿𬯀𬯎𬱖𬱟𬳵𬳶𬳽𬳿𬴂𬴃𬴊𬶋𬶍𬶏𬶐𬶟𬶠𬶨𬶭𬶮𬷕𬸘𬸚𬸣𬸦𬸪𬹼𬺈𬺓"
)


def is_han(cp: int) -> bool:
    return (
        (0x3400 <= cp <= 0x4DBF)
        or (0x4E00 <= cp <= 0x9FFF)
        or (0xF900 <= cp <= 0xFAFF)
        or (cp >= 0x20000)
    )


def gb2312_hanzi() -> set[int]:
    cps: set[int] = set()
    for b1 in range(0xB0, 0xF8):
        for b2 in range(0xA1, 0xFF):
            try:
                ch = bytes([b1, b2]).decode("gb2312")
            except UnicodeDecodeError:
                continue
            if len(ch) == 1:
                cps.add(ord(ch))
    return cps


def big5_level1_hanzi() -> set[int]:
    cps: set[int] = set()
    for b1 in range(0xA4, 0xC7):
        for b2 in (*range(0x40, 0x7F), *range(0xA1, 0xFF)):
            if b1 == 0xC6 and b2 > 0x7E:
                continue
            try:
                ch = bytes([b1, b2]).decode("big5")
            except UnicodeDecodeError:
                continue
            if len(ch) == 1 and is_han(ord(ch)):
                cps.add(ord(ch))
    return cps


def jis_level1_kanji() -> set[int]:
    cps: set[int] = set()
    for b1 in range(0xB0, 0xD0):
        for b2 in range(0xA1, 0xFF):
            if b1 == 0xCF and b2 > 0xD3:
                continue
            try:
                ch = bytes([b1, b2]).decode("euc_jp")
            except UnicodeDecodeError:
                continue
            if len(ch) == 1 and is_han(ord(ch)):
                cps.add(ord(ch))
    return cps


def load_unihan_tghz2013(path: Path) -> set[int]:
    if path.suffix.lower() == ".zip":
        with zipfile.ZipFile(path) as zf:
            text = zf.read("Unihan_Readings.txt").decode("utf-8")
    else:
        text = path.read_text(encoding="utf-8")
    return {
        int(line.split("\t")[0][2:], 16)
        for line in text.splitlines()
        if "\tkTGHZ2013\t" in line
    }


def repo_i18n_codepoints() -> set[int]:
    cps: set[int] = set()
    for ftl in sorted((REPO_ROOT / "assets" / "i18n").glob("*/translation.ftl")):
        cps.update(ord(ch) for ch in ftl.read_text(encoding="utf-8") if ord(ch) >= 0x20)
    for tsx in sorted((REPO_ROOT / "crates" / "dangofbt-overlay" / "ui").rglob("*.tsx")):
        cps.update(ord(ch) for ch in tsx.read_text(encoding="utf-8") if ord(ch) >= 0x20)
    return cps


def target_han_codepoints(unihan_path: Path | None = None) -> set[int]:
    cps = gb2312_hanzi() | big5_level1_hanzi() | jis_level1_kanji()
    if unihan_path is not None:
        cps |= load_unihan_tghz2013(unihan_path)
    else:
        cps |= {ord(ch) for ch in TGHZ2013_EXTRA}
    return cps


def subset_font(input_path: Path, output_path: Path, unihan_path: Path | None) -> None:
    font = TTFont(input_path)
    source_cmap = set(font.getBestCmap().keys())
    all_non_han = {cp for cp in source_cmap if not is_han(cp)}
    wanted = all_non_han | repo_i18n_codepoints() | target_han_codepoints(unihan_path)

    opts = Options()
    opts.drop_tables += ["vmtx", "vhea"]
    opts.layout_features = list(HORIZONTAL_FEATURES)
    opts.name_IDs = ["*"]
    opts.name_legacy = True
    opts.glyph_names = False

    subsetter = Subsetter(options=opts)
    subsetter.populate(unicodes=wanted)
    subsetter.subset(font)

    font.flavor = "woff2"
    output_path.parent.mkdir(parents=True, exist_ok=True)
    font.save(output_path)

    print(
        f"wrote {output_path.relative_to(REPO_ROOT)}: "
        f"{output_path.stat().st_size:,} B, "
        f"{font['maxp'].numGlyphs:,} glyphs, "
        f"{len(font.getBestCmap()):,} codepoints"
    )


def check_font(font_path: Path, unihan_path: Path | None) -> int:
    font = TTFont(font_path)
    cmap = set(font.getBestCmap().keys())
    required = target_han_codepoints(unihan_path)
    for locale in ("zh-Hans", "zh-Hant", "ja"):
        ftl = REPO_ROOT / "assets" / "i18n" / locale / "translation.ftl"
        required.update(ord(ch) for ch in ftl.read_text(encoding="utf-8") if ord(ch) >= 0x20)

    missing = sorted(required - cmap)
    if missing:
        sample = ", ".join(f"U+{cp:04X}({chr(cp)})" for cp in missing[:20])
        print(f"ERROR: {len(missing)} required codepoints missing from {font_path}: {sample}", file=sys.stderr)
        return 1

    family = font["name"].getDebugName(16) or font["name"].getDebugName(1)
    copyright_str = font["name"].getDebugName(0) or ""
    if family != "Noto Sans SC UI":
        print(f"ERROR: unexpected font family {family!r}", file=sys.stderr)
        return 1
    if "Adobe" not in copyright_str:
        print(f"ERROR: missing OFL copyright notice in name table: {copyright_str!r}", file=sys.stderr)
        return 1
    for drop_tbl in ("vmtx", "vhea"):
        if drop_tbl in font:
            print(f"ERROR: unexpected vertical table {drop_tbl}", file=sys.stderr)
            return 1

    print(
        f"OK: {font_path.relative_to(REPO_ROOT)} "
        f"({font_path.stat().st_size:,} B, {font['maxp'].numGlyphs:,} glyphs, {len(cmap):,} codepoints)"
    )
    return 0


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--input", type=Path, help="Full upstream NotoSansSC-UI[wght] WOFF2 or TTF")
    parser.add_argument("--output", type=Path, default=DEFAULT_OUTPUT, help="Output WOFF2 path")
    parser.add_argument("--unihan", type=Path, help="Optional Unihan.zip or Unihan_Readings.txt for kTGHZ2013")
    parser.add_argument("--check", action="store_true", help="Verify the output font covers all required codepoints")
    args = parser.parse_args()

    if args.check:
        return check_font(args.output, args.unihan)
    if args.input is None:
        parser.error("--input is required unless --check is set")
    subset_font(args.input, args.output, args.unihan)
    return check_font(args.output, args.unihan)


if __name__ == "__main__":
    raise SystemExit(main())
