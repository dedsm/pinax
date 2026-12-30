use std::fs;

use serde_json::json;

use crate::waiting::script;
use crate::{Client, SetUp, checkout};

const SMALL: &str = "docs/design/web-app/app-icon-small.svg";

const LARGE: &str = "docs/design/web-app/app-icon.svg";

const IN_THE_TAB: &str = "(async () => {
    const icons = [...document.querySelectorAll('link[rel~=icon]')];
    const got = await Promise.all(icons.map((icon) => fetch(icon.href)));
    return Promise.all(got.map(async (one) => [one.status, one.headers.get('content-type').split(';')[0], await one.text()]));
})()";

const LINES_ON_EACH: &str = "(async (svg) => {
    const drawn = new Image();
    drawn.src = `data:image/svg+xml,${encodeURIComponent(svg)}`;
    await drawn.decode();
    const pen = new OffscreenCanvas(256, 256).getContext('2d');
    pen.drawImage(drawn, 0, 0, 256, 256);
    return [80, 176].map((across) => {
        const { data } = pen.getImageData(across, 73, 1, 110);
        const isWax = Array.from({ length: 110 }, (_, down) => data[down * 4 + 2] > 120);
        return isWax.filter((is, down) => is && !isWax[down - 1]).length;
    });
})";

#[track_caller]
pub fn has_the_icon_of_a_tab(client: &mut Client) {
    let [small, large] =
        [SMALL, LARGE].map(|file| fs::read_to_string(checkout().join(file)).set_up("an approved icon"));
    client.has(script(IN_THE_TAB).called("the icons the page names"), json!([[200, "image/svg+xml", small]]));
    for (icon, lines) in [(small, [2, 2]), (large, [3, 3])] {
        let drawn = script(&format!("{LINES_ON_EACH}({icon:?})"));
        client.has(drawn.called("the lines on each of its two tablets"), json!(lines));
    }
}
