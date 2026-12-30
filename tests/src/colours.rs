use serde_json::Value;

use crate::Client;
use crate::waiting::{Reading, read_as, script, texts};

pub type Paint = [u8; 3];

pub struct Palette {
    pub scheme: &'static str,
    pub page: Paint,
    pub sheet: Paint,
    pub dialog: Paint,
    pub paper: Paint,
    pub beside: Paint,
    pub ink: Paint,
    pub quiet: Paint,
    pub line: Paint,
    pub control: Paint,
    pub link: Paint,
    pub strong: Paint,
    pub red: Paint,
    pub amber: Paint,
    pub green: Paint,
    pub purple: Paint,
    pub program_s: [(&'static str, Paint); 3],
}

pub const LIGHT: Palette = Palette {
    scheme: "light",
    page: [0xfd, 0xf7, 0xed],
    sheet: [0xff, 0xff, 0xfb],
    dialog: [0xff, 0xff, 0xfb],
    paper: [0xff, 0xff, 0xfb],
    beside: [0xfd, 0xf7, 0xed],
    ink: [0x27, 0x22, 0x18],
    quiet: [0x67, 0x61, 0x55],
    line: [0xde, 0xd7, 0xc9],
    control: [0xfd, 0xf7, 0xed],
    link: [0x88, 0x46, 0x1c],
    strong: [0x88, 0x46, 0x1c],
    red: [0xd1, 0x24, 0x2f],
    amber: [0x9a, 0x67, 0x00],
    green: [0x1a, 0x7f, 0x37],
    purple: [0x82, 0x50, 0xdf],
    program_s: [("34", [0x09, 0x69, 0xda]), ("37", [0x59, 0x63, 0x6e]), ("90", [0x39, 0x3f, 0x46])],
};

pub const DARK: Palette = Palette {
    scheme: "dark",
    page: [0x16, 0x0f, 0x09],
    sheet: [0x20, 0x19, 0x13],
    dialog: [0x25, 0x1b, 0x15],
    paper: [0x16, 0x0f, 0x09],
    beside: [0x20, 0x19, 0x13],
    ink: [0xfc, 0xf4, 0xec],
    quiet: [0x9d, 0x95, 0x8e],
    line: [0x4a, 0x42, 0x3b],
    control: [0x2d, 0x26, 0x1f],
    link: [0xe5, 0xa3, 0x7b],
    strong: [0x9c, 0x57, 0x31],
    red: [0xf8, 0x51, 0x49],
    amber: [0xd2, 0x99, 0x22],
    green: [0x3f, 0xb9, 0x50],
    purple: [0xab, 0x7d, 0xf8],
    program_s: [("34", [0x58, 0xa6, 0xff]), ("37", [0xf0, 0xf6, 0xfc]), ("90", [0x65, 0x6c, 0x76])],
};

pub fn palette(scheme: &str) -> &'static Palette {
    if scheme == LIGHT.scheme { &LIGHT } else { &DARK }
}

const COLD: &str = "(() => {
    const pen = new OffscreenCanvas(1, 1).getContext('2d', { willReadFrequently: true });
    const judged = new Map();
    const isCold = (colour, isGround) => {
        if (!judged.has(colour)) {
            pen.clearRect(0, 0, 1, 1);
            pen.fillStyle = colour;
            pen.fillRect(0, 0, 1, 1);
            const [red, green, blue, seen] = pen.getImageData(0, 0, 1, 1).data;
            judged.set(colour, [blue > green && green >= red, seen === 255 && red === green && green === blue]);
        }
        return judged.get(colour)[0] || (isGround && judged.get(colour)[1]);
    };
    const SIDES = ['Top', 'Right', 'Bottom', 'Left'];
    const painted = (at, part) => {
        const held = getComputedStyle(at, part);
        if (part && (held.content === 'none' || held.content === 'normal') && part !== '::placeholder') return [];
        const has = (width, style) => parseFloat(held[width]) > 0 && held[style] !== 'none';
        const writes = part || at.matches('svg, svg *, input, textarea, select')
            || [...at.childNodes].some((one) => one.nodeType === Node.TEXT_NODE && one.data.trim());
        return [
            ...(writes ? ['color'] : []),
            ...(at.matches('svg *') ? ['fill', 'stroke'] : []),
            ...(part === '::placeholder' ? [] : ['backgroundColor', 'backgroundImage', 'boxShadow']),
            ...SIDES.map((side) => `border${side}`).filter((side) => has(`${side}Width`, `${side}Style`)).map((side) => `${side}Color`),
            ...(has('outlineWidth', 'outlineStyle') ? ['outlineColor'] : []),
        ].map((what) => [`${part ?? ''} ${what}`, held[what]]);
    };
    const found = new Set();
    for (const at of document.querySelectorAll('html, body, body *')) {
        if (getComputedStyle(at).clip === 'rect(0px, 0px, 0px, 0px)') continue;
        if (at.closest('.xterm') && !at.matches('.xterm') || !at.checkVisibility({ visibilityProperty: true })) continue;
        const parts = [null, '::before', '::after', ...(at.matches('input, textarea') ? ['::placeholder'] : [])];
        for (const [what, value] of parts.flatMap((part) => painted(at, part))) {
            const cold = (value.match(/(?:rgba?|hsla?|oklab|oklch|lab|lch|color)\\([^()]*\\)/g) ?? []).filter((one) => isCold(one, what === ' backgroundColor'));
            if (cold.length) found.add(`${at.tagName.toLowerCase()} “${at.textContent.trim().slice(0, 30)}”${what}: ${cold[0]}`);
        }
    }
    return [...found].slice(0, 20);
})()";

#[track_caller]
pub fn nothing_is_cold(client: &mut Client) {
    let cold = texts(COLD).called("what is blue, a grey that leans to it, or a ground with no warmth");
    client.has(cold, Vec::<String>::new());
}

const PAINT: &str = "((found, part, what) => {
    if (!found) return null;
    const pen = new OffscreenCanvas(1, 1).getContext('2d');
    pen.fillStyle = getComputedStyle(found, part)[what].match(/[a-z]+\\([^()]*\\)/)?.[0] ?? 'transparent';
    pen.fillRect(0, 0, 1, 1);
    const [red, green, blue, seen] = pen.getImageData(0, 0, 1, 1).data;
    return seen === 255 ? [red, green, blue] : null;
})";

pub fn paint(of: &str, part: Option<&str>, what: &str) -> Reading<Option<Paint>> {
    let part = part.map_or("null".to_owned(), |part| format!("{part:?}"));
    script(&format!("{PAINT}({of}, {part}, {what:?})"))
        .map(|found: Value| if found.is_null() { None } else { Some(read_as(found)) })
}

pub fn is_near(found: Paint, wanted: Paint) -> bool {
    found.iter().zip(wanted).all(|(found, wanted)| found.abs_diff(wanted) <= 2)
}

#[track_caller]
pub fn is_painted(client: &mut Client, name: &str, painted: Reading<Option<Paint>>, wanted: Paint) {
    client.waits_for(painted.called(name), &format!("{wanted:?}, give or take 2"), |found| {
        found.is_some_and(|found| is_near(found, wanted))
    });
}

const GROUND: &str = "((at) => {
    while (at && getComputedStyle(at).backgroundColor === 'rgba(0, 0, 0, 0)') at = at.parentElement;
    return at;
})";

pub fn ground_under(of: &str) -> Reading<Option<Paint>> {
    paint(&format!("{GROUND}({of})"), None, "backgroundColor")
}

const RINGED: &str = "(() => {
    const isRinged = (at) => parseFloat(getComputedStyle(at).outlineWidth) > 0 && getComputedStyle(at).outlineStyle !== 'none';
    let at = document.activeElement;
    while (at && !isRinged(at)) at = at.parentElement;
    return at;
})()";

pub fn ring() -> Reading<Option<Paint>> {
    paint(RINGED, None, "outlineColor")
}

pub fn that_says(within: &str, words: &str) -> String {
    format!(
        "[...document.querySelectorAll({within:?})].filter((at) => at.checkVisibility() \
         && at.textContent.trim() === {words:?}).at(-1)"
    )
}
