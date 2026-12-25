//! Material Design 3 (Material Symbols Rounded, 24×24 optical grid) vector icon set.
//!
//! Used automatically across the sidebar, settings rail, composer, titlebar, and plugin UI
//! whenever the Material You (M3 Expressive) skin is active.

#![forbid(unsafe_code)]

use rune::Icon;

use crate::excode_style::is_material_you;

// ---- Sidebar & Navigation ----

pub static M3_EDIT_SQUARE: Icon = Icon {
    name: "m3-edit-square",
    view: 24.0,
    body: r#"<path d="M5 21q-.825 0-1.412-.587T3 19V5q0-.825.588-1.412T5 3h7q.425 0 .713.288T13 4t-.288.713T12 5H5v14h14v-7q0-.425.288-.712T20 11t.713.288T21 12v7q0 .825-.587 1.413T19 21zm4.7-5.3q-.3-.3-.3-.7v-2.425q0-.4.15-.763t.425-.637l8.6-8.6q.3-.3.675-.45t.75-.15q.4 0 .763.15t.662.45L22.85 4.05q.3.275.438.65t.137.75q0 .375-.137.75t-.438.65l-8.575 8.575q-.275.275-.638.425t-.762.15H10.4q-.4 0-.7-.3m10.75-10.25L19.05 4.05l-1.425 1.425 1.4 1.4z" fill="currentColor"/>"#,
};

pub static M3_HOME: Icon = Icon {
    name: "m3-home",
    view: 24.0,
    body: r#"<path d="M6 19h3v-5q0-.425.288-.712T10 13h4q.425 0 .713.288T15 14v5h3v-9l-6-4.5L6 10zm-2 0v-9q0-.475.213-.9t.587-.7l6-4.5q.525-.4 1.2-.4t1.2.4l6 4.5q.375.275.588.7T20 10v9q0 .825-.588 1.413T18 21h-4q-.425 0-.712-.288T13 20v-5h-2v5q0 .425-.288.713T10 21H6q-.825 0-1.412-.587T4 19" fill="currentColor"/>"#,
};

pub static M3_SEARCH: Icon = Icon {
    name: "m3-search",
    view: 24.0,
    body: r#"<path d="M9.5 16q-2.725 0-4.612-1.888T3 9.5t1.888-4.612T9.5 3t4.613 1.888T16 9.5q0 1.1-.35 2.075T14.7 13.3l5.6 5.6q.275.275.275.7t-.275.7t-.7.275t-.7-.275l-5.6-5.6q-.75.6-1.725.95T9.5 16m0-2q1.875 0 3.188-1.312T14 9.5t-1.312-3.187T9.5 5T6.313 6.313T5 9.5t1.313 3.188T9.5 14" fill="currentColor"/>"#,
};

pub static M3_SCHEDULE: Icon = Icon {
    name: "m3-schedule",
    view: 24.0,
    body: r#"<path d="m15.3 16.7 1.4-1.4-3.7-3.7V7h-2v5.4zM12 22q-2.075 0-3.9-.788t-3.175-2.137T2.788 15.9T2 12t.788-3.9t2.137-3.175T8.1 2.788T12 2t3.9.788t3.175 2.137T21.213 8.1T22 12t-.788 3.9t-2.137 3.175t-3.175 2.138T12 22m0-2q3.325 0 5.663-2.337T20 12t-2.337-5.663T12 4T6.337 6.338T4 12t2.338 5.663T12 20" fill="currentColor"/>"#,
};

pub static M3_MENU: Icon = Icon {
    name: "m3-menu",
    view: 24.0,
    body: r#"<path d="M4 18q-.425 0-.712-.288T3 17t.288-.712T4 16h16q.425 0 .713.288T21 17t-.288.713T20 18zm0-5q-.425 0-.712-.288T3 12t.288-.712T4 11h16q.425 0 .713.288T21 12t-.288.713T20 13zm0-5q-.425 0-.712-.288T3 7t.288-.712T4 6h16q.425 0 .713.288T21 7t-.288.713T20 8z" fill="currentColor"/>"#,
};

pub static M3_DOCK_LEFT: Icon = Icon {
    name: "m3-dock-left",
    view: 24.0,
    body: r#"<path d="M5 21q-.825 0-1.412-.587T3 19V5q0-.825.588-1.412T5 3h14q.825 0 1.413.588T21 5v14q0 .825-.587 1.413T19 21zm5-2h9V5h-9zM8 19V5H5v14z" fill="currentColor"/>"#,
};

pub static M3_TUNE: Icon = Icon {
    name: "m3-tune",
    view: 24.0,
    body: r#"<path d="M12 21q-.425 0-.712-.288T11 20v-4q0-.425.288-.712T12 15t.713.288T13 16v1h7q.425 0 .713.288T21 18t-.288.713T20 19h-7v1q0 .425-.288.713T12 21m-8-2q-.425 0-.712-.288T3 18t.288-.712T4 17h4q.425 0 .713.288T9 18t-.288.713T8 19zm4-4q-.425 0-.712-.288T7 14v-1H4q-.425 0-.712-.288T3 12t.288-.712T4 11h3v-1q0-.425.288-.712T8 9t.713.288T9 10v4q0 .425-.288.713T8 15m4-2q-.425 0-.712-.288T11 12t.288-.712T12 11h8q.425 0 .713.288T21 12t-.288.713T20 13zm4-4q-.425 0-.712-.288T15 8V4q0-.425.288-.712T16 3t.713.288T17 4v1h3q.425 0 .713.288T21 6t-.288.713T20 7h-3v1q0 .425-.288.713T16 9M4 7q-.425 0-.712-.288T3 6t.288-.712T4 5h8q.425 0 .713.288T13 6t-.288.713T12 7z" fill="currentColor"/>"#,
};

pub static M3_ARROW_BACK: Icon = Icon {
    name: "m3-arrow-back",
    view: 24.0,
    body: r#"<path d="m7.825 13 4.9 4.9q.3.3.288.7t-.313.7q-.3.275-.7.288t-.7-.288l-6.6-6.6q-.15-.15-.213-.325T4.426 12t.063-.375t.212-.325l6.6-6.6q.275-.275.688-.275t.712.275q.3.3.3.713t-.3.712L7.825 11H19q.425 0 .713.288T20 12t-.288.713T19 13z" fill="currentColor"/>"#,
};

pub static M3_CHEVRON_RIGHT: Icon = Icon {
    name: "m3-chevron-right",
    view: 24.0,
    body: r#"<path d="M12.6 12 8.7 8.1q-.275-.275-.275-.7t.275-.7t.7-.275t.7.275l4.6 4.6q.15.15.213.325t.062.375t-.062.375t-.213.325l-4.6 4.6q-.275.275-.7.275t-.7-.275t-.275-.7t.275-.7z" fill="currentColor"/>"#,
};

pub static M3_EXPAND_MORE: Icon = Icon {
    name: "m3-expand-more",
    view: 24.0,
    body: r#"<path d="M12 14.975q-.2 0-.375-.062T11.3 14.7l-4.6-4.6q-.275-.275-.275-.7t.275-.7t.7-.275t.7.275l3.9 3.9l3.9-3.9q.275-.275.7-.275t.7.275t.275.7t-.275.7l-4.6 4.6q-.15.15-.325.213t-.375.062" fill="currentColor"/>"#,
};

pub static M3_CLOSE: Icon = Icon {
    name: "m3-close",
    view: 24.0,
    body: r#"<path d="m12 13.4-4.9 4.9q-.275.275-.7.275t-.7-.275t-.275-.7t.275-.7l4.9-4.9-4.9-4.9q-.275-.275-.275-.7t.275-.7t.7-.275t.7.275l4.9 4.9 4.9-4.9q.275-.275.7-.275t.7.275t.275.7t-.275.7L13.4 12l4.9 4.9q.275.275.275.7t-.275.7t-.7.275t-.7-.275z" fill="currentColor"/>"#,
};

pub static M3_ADD: Icon = Icon {
    name: "m3-add",
    view: 24.0,
    body: r#"<path d="M11 13H6q-.425 0-.712-.288T5 12t.288-.712T6 11h5V6q0-.425.288-.712T12 5t.713.288T13 6v5h5q.425 0 .713.288T19 12t-.288.713T18 13h-5v5q0 .425-.288.713T12 19t-.712-.288T11 18z" fill="currentColor"/>"#,
};

pub static M3_CHECK: Icon = Icon {
    name: "m3-check",
    view: 24.0,
    body: r#"<path d="m9.55 15.15 8.475-8.475q.3-.3.7-.3t.7.3t.3.713t-.3.712l-9.175 9.2q-.3.3-.7.3t-.7-.3L4.55 13q-.3-.3-.288-.712t.313-.713t.713-.3t.712.3z" fill="currentColor"/>"#,
};

pub static M3_MORE_HORIZ: Icon = Icon {
    name: "m3-more-horiz",
    view: 24.0,
    body: r#"<path d="M6 14q-.825 0-1.412-.587T4 12t.588-1.412T6 10t1.413.588T8 12t-.587 1.413T6 14m6 0q-.825 0-1.412-.587T10 12t.588-1.412T12 10t1.413.588T14 12t-.587 1.413T12 14m6 0q-.825 0-1.412-.587T16 12t.588-1.412T18 10t1.413.588T20 12t-.587 1.413T18 14" fill="currentColor"/>"#,
};

// ---- Settings Navigation Rail ----

pub static M3_PALETTE: Icon = Icon {
    name: "m3-palette",
    view: 24.0,
    body: r#"<path d="M12 22q-2.05 0-3.875-.788t-3.187-2.15t-2.15-3.187T2 12q0-2.075.813-3.9t2.2-3.175T8.25 2.788T12.2 2q2 0 3.775.688t3.113 1.9t2.125 2.875T22 11.05q0 2.875-1.75 4.413T16 17h-1.85q-.225 0-.312.125t-.088.275q0 .3.375.863t.375 1.287q0 1.25-.687 1.85T12 22m-5.5-9q.65 0 1.075-.425T8 11.5t-.425-1.075T6.5 10t-1.075.425T5 11.5t.425 1.075T6.5 13m3-4q.65 0 1.075-.425T11 7.5t-.425-1.075T9.5 6t-1.075.425T8 7.5t.425 1.075T9.5 9m5 0q.65 0 1.075-.425T16 7.5t-.425-1.075T14.5 6t-1.075.425T13 7.5t.425 1.075T14.5 9m3 4q.65 0 1.075-.425T19 11.5t-.425-1.075T17.5 10t-1.075.425T16 11.5t.425 1.075T17.5 13M12 20q.225 0 .363-.125t.137-.325q0-.35-.375-.825T11.75 17.3q0-1.05.725-1.675T14.25 15H16q1.65 0 2.825-.962T20 11.05q0-3.025-2.312-5.038T12.2 4Q8.8 4 6.4 6.325T4 12q0 3.325 2.338 5.663T12 20" fill="currentColor"/>"#,
};

pub static M3_NOTIFICATIONS: Icon = Icon {
    name: "m3-notifications",
    view: 24.0,
    body: r#"<path d="M5 19q-.425 0-.712-.288T4 18t.288-.712T5 17h1v-7q0-2.075 1.25-3.687T10.5 4.2v-.7q0-.625.438-1.062T12 2t1.063.438T13.5 3.5v.7q2 .5 3.25 2.113T18 10v7h1q.425 0 .713.288T20 18t-.288.713T19 19zm7 3q-.825 0-1.412-.587T10 20h4q0 .825-.587 1.413T12 22m-4-5h8v-7q0-1.65-1.175-2.825T12 6T9.175 7.175T8 10z" fill="currentColor"/>"#,
};

pub static M3_KEYBOARD: Icon = Icon {
    name: "m3-keyboard",
    view: 24.0,
    body: r#"<path d="M4 19q-.825 0-1.412-.587T2 17V7q0-.825.588-1.412T4 5h16q.825 0 1.413.588T22 7v10q0 .825-.587 1.413T20 19zm0-2h16V7H4zm4-1h8v-2H8zm-3-3h2v-2H5zm3 0h2v-2H8zm3 0h2v-2h-2zm3 0h2v-2h-2zm3 0h2v-2h-2zM5 10h2V8H5zm3 0h2V8H8zm3 0h2V8h-2zm3 0h2V8h-2zm3 0h2V8h-2z" fill="currentColor"/>"#,
};

pub static M3_MEMORY: Icon = Icon {
    name: "m3-memory",
    view: 24.0,
    body: r#"<path d="M9 15V9h6v6zm2-2h2v-2h-2zm-1 8q-.425 0-.712-.288T9 20v-1H7q-.825 0-1.412-.587T5 17v-2H4q-.425 0-.712-.288T3 14t.288-.712T4 13h1v-2H4q-.425 0-.712-.288T3 10t.288-.712T4 9h1V7q0-.825.588-1.412T7 5h2V4q0-.425.288-.712T10 3t.713.288T11 4v1h2V4q0-.425.288-.712T14 3t.713.288T15 4v1h2q.825 0 1.413.588T19 7v2h1q.425 0 .713.288T21 10t-.288.713T20 11h-1v2h1q.425 0 .713.288T21 14t-.288.713T20 15h-1v2q0 .825-.587 1.413T17 19h-2v1q0 .425-.288.713T14 21t-.712-.288T13 20v-1h-2v1q0 .425-.288.713T10 21m-3-4h10V7H7z" fill="currentColor"/>"#,
};

pub static M3_AUTO_AWESOME: Icon = Icon {
    name: "m3-auto-awesome",
    view: 24.0,
    body: r#"<path d="m19 9-1.25-2.75L15 5l2.75-1.25L19 1l1.25 2.75L23 5l-2.75 1.25zm0 14-1.25-2.75L15 19l2.75-1.25L19 15l1.25 2.75L23 19l-2.75 1.25zM9 20l-2.5-5.5L1 12l5.5-2.5L9 4l2.5 5.5L17 12l-5.5 2.5zm0-4.85L10 13l2.15-1L10 11L9 8.85L8 11l-2.15 1L8 13z" fill="currentColor"/>"#,
};

pub static M3_EXTENSION: Icon = Icon {
    name: "m3-extension",
    view: 24.0,
    body: r#"<path d="M5 21q-.825 0-1.412-.587T3 19v-3.8q1.2-.2 2.1-1.087T6 12t-.9-2.112T3 8.8V5q0-.825.588-1.412T5 3h3.8q.2-1.2 1.088-2.1T12 0t2.113.9T15.2 3H19q.825 0 1.413.588T21 5v3.8q1.2.2 2.1 1.088T24 12t-.9 2.113T21 15.2V19q0 .825-.587 1.413T19 21h-3.8q-.2-1.2-1.087-2.1T12 18t-2.112.9T8.8 21zm0-2h2.3q.8-1.4 2.025-2.2T12 16t2.675.8T16.7 19H19v-5.3q1.35-.25 2.175-.812T22 12t-.825-.888T19 10.3V5h-5.3q-.25-1.35-.812-2.175T12 2t-.888.825T10.3 5H5v2.3q1.4.8 2.2 2.025T8 12t-.8 2.675T5 16.7z" fill="currentColor"/>"#,
};

pub static M3_FOLDER: Icon = Icon {
    name: "m3-folder",
    view: 24.0,
    body: r#"<path d="M4 20q-.825 0-1.412-.587T2 18V6q0-.825.588-1.412T4 4h5.175q.4 0 .763.15t.637.425L12 6h8q.825 0 1.413.588T22 8v10q0 .825-.587 1.413T20 20zm0-2h16V8h-8.825l-2-2H4z" fill="currentColor"/>"#,
};

pub static M3_ACCOUNT_TREE: Icon = Icon {
    name: "m3-account-tree",
    view: 24.0,
    body: r#"<path d="M16 21q-.425 0-.712-.288T15 20v-2h-4q-.825 0-1.412-.587T9 16V8H7v2q0 .425-.288.713T6 11H3q-.425 0-.712-.288T2 10V4q0-.425.288-.712T3 3h3q.425 0 .713.288T7 4v2h8V4q0-.425.288-.712T16 3h5q.425 0 .713.288T22 4v6q0 .425-.288.713T21 11h-5q-.425 0-.712-.288T15 10V8h-4v8h4v-2q0-.425.288-.712T16 13h5q.425 0 .713.288T22 14v6q0 .425-.288.713T21 21zm1-12h3V5h-3zm0 10h3v-4h-3z" fill="currentColor"/>"#,
};

pub static M3_DNS: Icon = Icon {
    name: "m3-dns",
    view: 24.0,
    body: r#"<path d="M5 21q-.825 0-1.412-.587T3 19v-4q0-.825.588-1.412T5 13h14q.825 0 1.413.588T21 15v4q0 .825-.587 1.413T19 21zm0-2h14v-4H5zm2-1q.425 0 .713-.288T8 17t-.288-.712T7 16t-.712.288T6 17t.288.713T7 18m-2-7q-.825 0-1.412-.587T3 9V5q0-.825.588-1.412T5 3h14q.825 0 1.413.588T21 5v4q0 .825-.587 1.413T19 11zm0-2h14V5H5zm2-1q.425 0 .713-.288T8 7t-.288-.712T7 6t-.712.288T6 7t.288.713T7 8" fill="currentColor"/>"#,
};

pub static M3_SCIENCE: Icon = Icon {
    name: "m3-science",
    view: 24.0,
    body: r#"<path d="M5 21q-.85 0-1.4-.575t-.55-1.4q0-.325.113-.637T3.5 17.8L9 11.2V5H7q-.425 0-.712-.288T6 4t.288-.712T7 3h10q.425 0 .713.288T18 4t-.288.713T17 5h-2v6.2l5.5 6.6q.225.275.338.588t.112.637q0 .825-.55 1.4T19 21zm1-2h12l-5-6V5h-2v8z" fill="currentColor"/>"#,
};

pub static M3_INFO: Icon = Icon {
    name: "m3-info",
    view: 24.0,
    body: r#"<path d="M12 17q.425 0 .713-.288T13 16v-4q0-.425-.288-.712T12 11t-.712.288T11 12v4q0 .425.288.713T12 17m0-8q.425 0 .713-.288T13 8t-.288-.712T12 7t-.712.288T11 8t.288.713T12 9m0 13q-2.075 0-3.9-.788t-3.175-2.137T2.788 15.9T2 12t.788-3.9t2.137-3.175T8.1 2.788T12 2t3.9.788t3.175 2.137T21.213 8.1T22 12t-.788 3.9t-2.137 3.175t-3.175 2.138T12 22m0-2q3.35 0 5.675-2.325T20 12t-2.325-5.675T12 4T6.325 6.325T4 12t2.325 5.675T12 20" fill="currentColor"/>"#,
};

pub static M3_LANGUAGE: Icon = Icon {
    name: "m3-language",
    view: 24.0,
    body: r#"<path d="M12 22q-2.075 0-3.9-.788t-3.175-2.137T2.788 15.9T2 12t.788-3.9t2.137-3.175T8.1 2.788T12 2t3.9.788t3.175 2.137T21.213 8.1T22 12t-.788 3.9t-2.137 3.175t-3.175 2.138T12 22m0-2q.9-.85 1.525-2.012T14.45 15h-4.9q.3 1.825.925 2.988T12 20m-2.6-.4q-.5-.975-.875-2.15T8.05 15H4.6q.575 1.55 1.813 2.775T9.4 19.6m5.2 0q1.75-.6 2.988-1.825T19.4 15h-3.45q-.125 1.275-.5 2.45T14.6 19.6M4.15 13h3.7q-.05-.5-.075-1t.075-1h-3.7q-.1.5-.125 1t.125 1m5.1 0h5.5q.075-.5.075-1t-.075-1h-5.5q-.075.5-.075 1t.075 1m6.9 0h3.7q.1-.5.125-1t-.125-1h-3.7q.05.5.075 1t-.075 1m-.2-4h3.45q-.575-1.55-1.812-2.775T14.6 4.4q.5.975.875 2.15T15.95 9m-6.4 0h4.9q-.3-1.825-.925-2.988T12 4q-.9.85-1.525 2.013T9.55 9m-4.95 0h3.45q.125-1.275.5-2.45T9.4 4.4Q7.65 5 6.413 6.225T4.6 9" fill="currentColor"/>"#,
};

pub static M3_DEVICES: Icon = Icon {
    name: "m3-devices",
    view: 24.0,
    body: r#"<path d="M3 19q-.425 0-.712-.288T2 18t.288-.712T3 17h1V7q0-.825.588-1.412T6 5h14q.425 0 .713.288T21 6t-.288.713T20 7H6v10h5q.425 0 .713.288T12 18t-.288.713T11 19zm12 1q-.425 0-.712-.288T14 19v-8q0-.425.288-.712T15 10h6q.425 0 .713.288T22 11v8q0 .425-.288.713T21 20zm1-3h4v-5h-4z" fill="currentColor"/>"#,
};

pub static M3_WALLPAPER: Icon = Icon {
    name: "m3-wallpaper",
    view: 24.0,
    body: r#"<path d="M5 21q-.825 0-1.412-.587T3 19V5q0-.825.588-1.412T5 3h14q.825 0 1.413.588T21 5v14q0 .825-.587 1.413T19 21zm0-2h14V5H5zm1-2h12l-3.75-5-3 4L9 13zm2.5-7q.625 0 1.063-.437T10 8.5t-.437-1.062T8.5 7t-1.062.438T7 8.5t.438 1.063T8.5 10" fill="currentColor"/>"#,
};

// ---- Composer & Common Actions ----

pub static M3_ARROW_UPWARD: Icon = Icon {
    name: "m3-arrow-upward",
    view: 24.0,
    body: r#"<path d="M11 19V7.825l-4.9 4.9q-.3.3-.7.288t-.7-.313q-.275-.3-.288-.7t.288-.7l6.6-6.6q.15-.15.325-.213T12 4.425t.375.063t.325.212l6.6 6.6q.275.275.275.688t-.275.712q-.3.3-.712.3t-.713-.3L13 7.825V19q0 .425-.288.713T12 20t-.712-.288T11 19" fill="currentColor"/>"#,
};

pub static M3_STOP: Icon = Icon {
    name: "m3-stop",
    view: 24.0,
    body: r#"<path d="M8 18q-.825 0-1.412-.587T6 16V8q0-.825.588-1.412T8 6h8q.825 0 1.413.588T18 8v8q0 .825-.587 1.413T16 18z" fill="currentColor"/>"#,
};

pub static M3_DELETE: Icon = Icon {
    name: "m3-delete",
    view: 24.0,
    body: r#"<path d="M7 21q-.825 0-1.412-.587T5 19V6q-.425 0-.712-.288T4 5t.288-.712T5 4h4q0-.425.288-.712T10 3h4q.425 0 .713.288T15 4h4q.425 0 .713.288T20 5t-.288.713T19 6v13q0 .825-.587 1.413T17 21zM17 6H7v13h10zm-7 11q.425 0 .713-.288T11 16V9q0-.425-.288-.712T10 8t-.712.288T9 9v7q0 .425.288.713T10 17m4 0q.425 0 .713-.288T15 16V9q0-.425-.288-.712T14 8t-.712.288T13 9v7q0 .425.288.713T14 17" fill="currentColor"/>"#,
};

pub static M3_CONTENT_COPY: Icon = Icon {
    name: "m3-content-copy",
    view: 24.0,
    body: r#"<path d="M9 18q-.825 0-1.412-.587T7 16V4q0-.825.588-1.412T9 2h9q.825 0 1.413.588T20 4v12q0 .825-.587 1.413T18 18zm0-2h9V4H9zm-4 6q-.825 0-1.412-.587T3 20V7q0-.425.288-.712T4 6t.713.288T5 7v13h10q.425 0 .713.288T16 21t-.288.713T15 22z" fill="currentColor"/>"#,
};

pub static M3_REFRESH: Icon = Icon {
    name: "m3-refresh",
    view: 24.0,
    body: r#"<path d="M12 20q-3.35 0-5.675-2.325T4 12t2.325-5.675T12 4q1.725 0 3.3.712T18 6.75V5q0-.425.288-.712T19 4t.713.288T20 5v5q0 .425-.288.713T19 11h-5q-.425 0-.712-.288T13 10t.288-.712T14 9h3.2q-.8-1.4-2.187-2.2T12 6Q9.5 6 7.75 7.75T6 12t1.75 4.25T12 18q1.7 0 3.113-.862t2.187-2.313q.2-.35.563-.487t.737-.013q.4.125.575.525t-.025.75q-1.025 2-2.925 3.2T12 20" fill="currentColor"/>"#,
};

pub static M3_TERMINAL: Icon = Icon {
    name: "m3-terminal",
    view: 24.0,
    body: r#"<path d="M4 20q-.825 0-1.412-.587T2 18V6q0-.825.588-1.412T4 4h16q.825 0 1.413.588T22 6v12q0 .825-.587 1.413T20 20zm0-2h16V8H4zm9-1q-.425 0-.712-.288T12 16t.288-.712T13 15h4q.425 0 .713.288T18 16t-.288.713T17 17zm-6.3-.3q-.275-.275-.275-.7t.275-.7l2.3-2.3-2.3-2.3q-.275-.275-.275-.7t.275-.7t.7-.275t.7.275l3 3q.15.15.213.325t.062.375t-.062.375t-.213.325l-3 3q-.275.275-.7.275t-.7-.275" fill="currentColor"/>"#,
};

pub static M3_SETTINGS: Icon = Icon {
    name: "m3-settings",
    view: 24.0,
    body: r#"<path d="M10.825 22q-.675 0-1.162-.45t-.588-1.1L8.85 18.8q-.325-.125-.612-.3t-.563-.375l-1.55.65q-.625.275-1.25.05t-.975-.8l-1.175-2.05q-.35-.575-.2-1.225t.675-1.075l1.325-1Q4.5 12.5 4.5 12.337v-.675q0-.162.025-.337l-1.325-1Q2.675 9.9 2.525 9.25t.2-1.225L3.9 5.975q.35-.575.975-.8t1.25.05l1.55.65q.275-.2.575-.375t.6-.3l.225-1.65q.1-.65.588-1.1T10.825 2h2.35q.675 0 1.163.45t.587 1.1l.225 1.65q.325.125.613.3t.562.375l1.55-.65q.625-.275 1.25-.05t.975.8l1.175 2.05q.35.575.2 1.225t-.675 1.075l-1.325 1q.025.175.025.338v.674q0 .163-.05.338l1.325 1q.525.425.675 1.075t-.2 1.225l-1.2 2.05q-.35.575-.975.8t-1.25-.05l-1.5-.65q-.275.2-.575.375t-.6.3l-.225 1.65q-.1.65-.587 1.1t-1.163.45zm1.225-6.5q1.45 0 2.475-1.025T15.55 12t-1.025-2.475T12.05 8.5q-1.475 0-2.488 1.025T8.55 12t1.013 2.475T12.05 15.5" fill="currentColor"/>"#,
};

pub static M3_BOOK_OPEN: Icon = Icon {
    name: "m3-book-open",
    view: 24.0,
    body: r#"<path d="M12 20q-1.75-1.1-3.7-1.65T4 17.8q-.825 0-1.412-.587T2 15.8V6.2q0-.85.575-1.425T4 4.2q2.2 0 4.213.638T12 6.6q1.775-1.125 3.788-1.762T20 4.2q.85 0 1.425.575T22 6.2v9.6q0 .825-.587 1.413T20 17.8q-2.35 0-4.3.55T12 20m-1-2.6V8.35q-1.525-1-3.288-1.575T4 6.2v9.6q1.9 0 3.663.45T11 17.4m2 0q1.575-.7 3.338-1.15T20 15.8V6.2q-1.95 0-3.712.575T13 8.35z" fill="currentColor"/>"#,
};

pub static M3_CHECKLIST: Icon = Icon {
    name: "m3-checklist",
    view: 24.0,
    body: r#"<path d="M5.55 19 2 15.45l1.4-1.4 2.125 2.125 4.25-4.25 1.4 1.425zm0-8L2 7.45l1.4-1.4 2.125 2.125 4.25-4.25 1.4 1.425zM13 17v-2h9v2zm0-8V7h9v2z" fill="currentColor"/>"#,
};

pub static M3_DARK_MODE: Icon = Icon {
    name: "m3-dark-mode",
    view: 24.0,
    body: r#"<path d="M12 21q-3.75 0-6.375-2.625T3 12t2.625-6.375T12 3q.35 0 .688.025t.662.075q-1.025.725-1.638 1.888T11.1 7.5q0 2.25 1.575 3.825T16.5 12.9q1.375 0 2.525-.613T20.9 10.65q.05.325.075.662T21 12q0 3.75-2.625 6.375T12 21" fill="currentColor"/>"#,
};

pub static M3_LIGHT_MODE: Icon = Icon {
    name: "m3-light-mode",
    view: 24.0,
    body: r#"<path d="M12 17q-2.075 0-3.537-1.463T7 12t1.463-3.537T12 7t3.538 1.463T17 12t-1.463 3.538T12 17m-7-4H2q-.425 0-.712-.288T1 12t.288-.712T2 11h3q.425 0 .713.288T6 12t-.288.713T5 13m17 0h-3q-.425 0-.712-.288T18 12t.288-.712T19 11h3q.425 0 .713.288T23 12t-.288.713T22 13M12 6q-.425 0-.712-.288T11 5V2q0-.425.288-.712T12 1t.713.288T13 2v3q0 .425-.288.713T12 6m0 17q-.425 0-.712-.288T11 22v-3q0-.425.288-.712T12 18t.713.288T13 19v3q0 .425-.288.713T12 23M6.35 7.75 4.9 6.3q-.275-.275-.275-.7t.275-.7t.7-.275t.7.275l1.45 1.45q.275.275.275.7t-.275.7t-.7.275t-.7-.275m11.35 11.35-1.45-1.45q-.275-.275-.275-.7t.275-.7t.7-.275t.7.275l1.45 1.45q.275.275.275.7t-.275.7t-.7.275t-.7-.275m0-11.35q-.275-.275-.275-.7t.275-.7L19.15 4.9q.275-.275.7-.275t.7.275t.275.7t-.275.7L19.1 7.75q-.275.275-.7.275t-.7-.275M4.9 19.1q-.275-.275-.275-.7t.275-.7l1.45-1.45q.275-.275.7-.275t.7.275t.275.7t-.275.7L6.3 19.1q-.275.275-.7.275t-.7-.275" fill="currentColor"/>"#,
};

pub static M3_BOLT: Icon = Icon {
    name: "m3-bolt",
    view: 24.0,
    body: r#"<path d="m10.55 18.2 5.175-6.2h-4l.725-5.675L7.825 13H11.3zM8 22l1-7H4l9-13h2l-1 8h6L10 22z" fill="currentColor"/>"#,
};

pub static M3_CODE: Icon = Icon {
    name: "m3-code",
    view: 24.0,
    body: r#"<path d="m8 18-6-6 6-6 1.425 1.425-4.6 4.6L9.4 16.6zm8 0-1.425-1.425 4.6-4.6L14.6 7.4 16 6l6 6z" fill="currentColor"/>"#,
};

pub static M3_CHAT: Icon = Icon {
    name: "m3-chat",
    view: 24.0,
    body: r#"<path d="M6 14h8v-2H6zm0-3h12V9H6zm0-3h12V6H6zM2 22V4q0-.825.588-1.412T4 2h16q.825 0 1.413.588T22 4v12q0 .825-.587 1.413T20 18H6zm3.15-6H20V4H4v13.125z" fill="currentColor"/>"#,
};

pub static M3_STAR: Icon = Icon {
    name: "m3-star",
    view: 24.0,
    body: r#"<path d="m8.85 16.825 3.15-1.9 3.15 1.925-.825-3.6 2.775-2.4-3.65-.325-1.45-3.4-1.45 3.375-3.65.325 2.775 2.425zM5.825 21l1.625-7.025L2 9.25l7.2-.625L12 2l2.8 6.625 7.2.625-5.45 4.725L18.175 21 12 17.275z" fill="currentColor"/>"#,
};

pub static M3_PIN: Icon = Icon {
    name: "m3-pin",
    view: 24.0,
    body: r#"<path d="m16 12 2 2v2h-5v6l-1 1-1-1v-6H6v-2l2-2V5H7V3h10v2h-1zm-7.15 2h6.3L14 12.85V5h-4v7.85z" fill="currentColor"/>"#,
};

pub static M3_FILE: Icon = Icon {
    name: "m3-file",
    view: 24.0,
    body: r#"<path d="M6 22q-.825 0-1.412-.587T4 20V4q0-.825.588-1.412T6 2h8l6 6v12q0 .825-.587 1.413T18 22zm7-13V4H6v16h12V9z" fill="currentColor"/>"#,
};

pub static M3_SHAPES: Icon = Icon {
    name: "m3-shapes",
    view: 24.0,
    body: r#"<path d="M12 2 6.5 11h11zm0 3.84L13.93 9h-3.87zM17.5 13c-2.49 0-4.5 2.01-4.5 4.5s2.01 4.5 4.5 4.5 4.5-2.01 4.5-4.5-2.01-4.5-4.5-4.5m0 7a2.5 2.5 0 0 1 0-5 2.5 2.5 0 0 1 0 5M3 21.5h8v-8H3zm2-6h4v4H5z" fill="currentColor"/>"#,
};

pub static M3_PLAY: Icon = Icon {
    name: "m3-play",
    view: 24.0,
    body: r#"<path d="M8 19V5l11 7zm2-3.65L15.25 12 10 8.65z" fill="currentColor"/>"#,
};

pub static M3_FILTER: Icon = Icon {
    name: "m3-filter",
    view: 24.0,
    body: r#"<path d="M10 18v-2h4v2zm-4-5v-2h12v2zM3 8V6h18v2z" fill="currentColor"/>"#,
};

pub static M3_LINK: Icon = Icon {
    name: "m3-link",
    view: 24.0,
    body: r#"<path d="M11 17H7q-2.075 0-3.537-1.463T2 12t1.463-3.537T7 7h4v2H7q-1.25 0-2.125.875T4 12t.875 2.125T7 15h4zm-3-4v-2h8v2zm5 4v-2h4q1.25 0 2.125-.875T20 12t-.875-2.125T17 9h-4V7h4q2.075 0 3.538 1.463T22 12t-1.463 3.538T17 17z" fill="currentColor"/>"#,
};

pub static M3_DOWNLOAD: Icon = Icon {
    name: "m3-download",
    view: 24.0,
    body: r#"<path d="m12 16-5-5 1.4-1.45 2.6 2.6V4h2v8.15l2.6-2.6L17 11zm-6 4q-.825 0-1.412-.587T4 18v-3h2v3h12v-3h2v3q0 .825-.587 1.413T18 20z" fill="currentColor"/>"#,
};

pub static M3_LOCK: Icon = Icon {
    name: "m3-lock",
    view: 24.0,
    body: r#"<path d="M6 22q-.825 0-1.412-.587T4 20V10q0-.825.588-1.412T6 8h1V6q0-2.075 1.463-3.537T12 1t3.538 1.463T17 6v2h1q.825 0 1.413.588T20 10v10q0 .825-.587 1.413T18 22zm0-2h12V10H6zm6-3q.825 0 1.413-.587T14 15t-.587-1.412T12 13t-1.412.588T10 15t.588 1.413T12 17M9 8h6V6q0-1.25-.875-2.125T12 3t-2.125.875T9 6z" fill="currentColor"/>"#,
};

pub static M3_SHAPE_PILL: Icon = Icon {
    name: "m3-pill",
    view: 24.0,
    body: r#"<path d="M7 17q-2.075 0-3.537-1.463T2 12t1.463-3.537T7 7h10q2.075 0 3.538 1.463T22 12t-1.462 3.538T17 17zm0-2h10q1.25 0 2.125-.875T20 12t-.875-2.125T17 9H7q-1.25 0-2.125.875T4 12t.875 2.125T7 15" fill="currentColor"/>"#,
};

pub static M3_SHAPE_COOKIE: Icon = Icon {
    name: "m3-cookie",
    view: 24.0,
    body: r#"<path d="M12 2.25q1.05 0 1.925.55t1.325 1.45q.975-.15 1.95.225t1.6 1.15t.95 1.725t-.075 1.975q.85.55 1.325 1.45t.475 1.925q0 1.05-.55 1.925t-1.45 1.325q.15.975-.225 1.95t-1.15 1.6t-1.725.95t-1.975-.075q-.55.85-1.45 1.325T12 21.75q-1.05 0-1.925-.55T8.75 19.75q-.975.15-1.95-.225t-1.6-1.15t-.95-1.725t.075-1.975q-.85-.55-1.325-1.45T2.25 12q0-1.05.55-1.925T4.25 8.75q-.15-.975.225-1.95t1.15-1.6t1.725-.95t1.975.075q.55-.85 1.45-1.325T12 2.25m0 2.25q-.75 0-1.325.475t-.775 1.2q-.675-.35-1.425-.2t-1.275.675t-.675 1.275t.2 1.425q-.725.2-1.2.775T5.05 11.45q0 .75.475 1.325t1.2.775q-.35.675-.2 1.425t.675 1.275t1.275.675t1.425-.2q.2.725.775 1.2T12 18.95q.75 0 1.325-.475t.775-1.2q.675.35 1.425.2t1.275-.675t.675-1.275t-.2-1.425q.725-.2 1.2-.775t.475-1.325t-.475-1.325t-1.2-.775q.35-.675.2-1.425t-.675-1.275t-1.275-.675t-1.425.2q-.2-.725-.775-1.2T12 4.5" fill="currentColor"/>"#,
};

pub static M3_SHAPE_SQUIRCLE: Icon = Icon {
    name: "m3-squircle",
    view: 24.0,
    body: r#"<path d="M8 21q-2.075 0-3.537-1.463T3 16V8q0-2.075 1.463-3.537T8 3h8q2.075 0 3.538 1.463T21 8v8q0 2.075-1.462 3.538T16 21zm0-2h8q1.25 0 2.125-.875T19 16V8q0-1.25-.875-2.125T16 5H8q-1.25 0-2.125.875T5 8v8q0 1.25.875 2.125T8 19" fill="currentColor"/>"#,
};

pub static M3_SHAPE_CLOVER: Icon = Icon {
    name: "m3-clover",
    view: 24.0,
    body: r#"<path d="M12 20.5q-1.85 0-3.175-1.325T7.5 16q0-.4.075-.775t.225-.725q-.35.15-.725.225T6.3 14.8q-1.85 0-3.175-1.325T1.8 10.3q0-1.85 1.325-3.175T6.3 5.8q.4 0 .775.075t.725.225q-.15-.35-.225-.725T7.5 4.6q0-1.85 1.325-3.175T12 .1t3.175 1.325T16.5 4.6q0 .4-.075.775t-.225.725q.35-.15.725-.225t.775-.075q1.85 0 3.175 1.325T22.2 10.3t-1.325 3.175T17.7 14.8q-.4 0-.775-.075t-.725-.225q.15.35.225.725t.075.775q0 1.85-1.325 3.175T12 20.5" fill="currentColor"/>"#,
};

pub static M3_CHEVRON_LEFT: Icon = Icon {
    name: "m3-chevron-left",
    view: 24.0,
    body: r#"<path d="m14 18-6-6 6-6 1.4 1.4-4.6 4.6 4.6 4.6z" fill="currentColor"/>"#,
};

// ---- Status, Feedback & System ----

pub static M3_WARNING: Icon = Icon {
    name: "m3-warning",
    view: 24.0,
    body: r#"<path d="M2.725 21q-.275 0-.5-.137t-.35-.363t-.137-.488t.137-.512l9.25-16q.15-.25.388-.375T12 3t.488.125t.387.375l9.25 16q.15.25.138.513t-.138.487t-.35.363t-.5.137zm1.725-2h15.1L12 6zM12 18q.425 0 .713-.288T13 17t-.288-.712T12 16t-.712.288T11 17t.288.713T12 18m0-3q.425 0 .713-.288T13 14v-3q0-.425-.288-.712T12 10t-.712.288T11 11v3q0 .425.288.713T12 15" fill="currentColor"/>"#,
};

pub static M3_ERROR: Icon = Icon {
    name: "m3-error",
    view: 24.0,
    body: r#"<path d="M12 17q.425 0 .713-.288T13 16t-.288-.712T12 15t-.712.288T11 16t.288.713T12 17m0-4q.425 0 .713-.288T13 12V8q0-.425-.288-.712T12 7t-.712.288T11 8v4q0 .425.288.713T12 13m0 9q-2.075 0-3.9-.788t-3.175-2.137T2.788 15.9T2 12t.788-3.9t2.137-3.175T8.1 2.788T12 2t3.9.788t3.175 2.137T21.213 8.1T22 12t-.788 3.9t-2.137 3.175t-3.175 2.138T12 22m0-2q3.35 0 5.675-2.325T20 12t-2.325-5.675T12 4T6.325 6.325T4 12t2.325 5.675T12 20" fill="currentColor"/>"#,
};

pub static M3_CHECK_CIRCLE: Icon = Icon {
    name: "m3-check-circle",
    view: 24.0,
    body: r#"<path d="m10.6 16.6 7.05-7.05-1.4-1.4-5.65 5.65-2.85-2.85-1.4 1.4zM12 22q-2.075 0-3.9-.788t-3.175-2.137T2.788 15.9T2 12t.788-3.9t2.137-3.175T8.1 2.788T12 2t3.9.788t3.175 2.137T21.213 8.1T22 12t-.788 3.9t-2.137 3.175t-3.175 2.138T12 22m0-2q3.35 0 5.675-2.325T20 12t-2.325-5.675T12 4T6.325 6.325T4 12t2.325 5.675T12 20" fill="currentColor"/>"#,
};

pub static M3_CANCEL: Icon = Icon {
    name: "m3-cancel",
    view: 24.0,
    body: r#"<path d="m12 13.4 2.9 2.9q.275.275.7.275t.7-.275t.275-.7t-.275-.7L13.4 12l2.9-2.9q.275-.275.275-.7t-.275-.7t-.7-.275t-.7.275L12 10.6 9.1 7.7q-.275-.275-.7-.275t-.7.275t-.275.7t.275.7l2.9 2.9-2.9 2.9q-.275.275-.275.7t.275.7t.7.275t.7-.275zm0 8.6q-2.075 0-3.9-.788t-3.175-2.137T2.788 15.9T2 12t.788-3.9t2.137-3.175T8.1 2.788T12 2t3.9.788t3.175 2.137T21.213 8.1T22 12t-.788 3.9t-2.137 3.175t-3.175 2.138T12 22m0-2q3.35 0 5.675-2.325T20 12t-2.325-5.675T12 4T6.325 6.325T4 12t2.325 5.675T12 20" fill="currentColor"/>"#,
};

pub static M3_BLOCK: Icon = Icon {
    name: "m3-block",
    view: 24.0,
    body: r#"<path d="M12 22q-2.075 0-3.9-.788t-3.175-2.137T2.788 15.9T2 12t.788-3.9t2.137-3.175T8.1 2.788T12 2t3.9.788t3.175 2.137T21.213 8.1T22 12t-.788 3.9t-2.137 3.175t-3.175 2.138T12 22m0-2q1.35 0 2.575-.437t2.25-1.238L5.675 7.175q-.8 1.025-1.237 2.25T4 12q0 3.35 2.325 5.675T12 20m6.325-3.175q.8-1.025 1.238-2.25T20 12q0-3.35-2.325-5.675T12 4q-1.35 0-2.575.438t-2.25 1.237z" fill="currentColor"/>"#,
};

pub static M3_HELP: Icon = Icon {
    name: "m3-help",
    view: 24.0,
    body: r#"<path d="M11.95 18q.525 0 .888-.363t.362-.887t-.362-.888t-.888-.362t-.887.363t-.363.887t.363.888t.887.362m-.9-3.85h1.85q0-.825.188-1.3t1.062-1.3q.65-.65 1.025-1.238T15.55 8.9q0-1.4-1.025-2.15T12.1 6q-1.425 0-2.312.75T8.55 8.55l1.65.65q.125-.45.563-.975T12.1 7.7q.8 0 1.2.438t.4.962q0 .5-.3.938t-.75.812q-1.1.975-1.35 1.475t-.25 1.825M12 22q-2.075 0-3.9-.788t-3.175-2.137T2.788 15.9T2 12t.788-3.9t2.137-3.175T8.1 2.788T12 2t3.9.788t3.175 2.137T21.213 8.1T22 12t-.788 3.9t-2.137 3.175t-3.175 2.138T12 22m0-2q3.35 0 5.675-2.325T20 12t-2.325-5.675T12 4T6.325 6.325T4 12t2.325 5.675T12 20" fill="currentColor"/>"#,
};

pub static M3_UNDO: Icon = Icon {
    name: "m3-undo",
    view: 24.0,
    body: r#"<path d="M7 19q-.425 0-.712-.288T6 18t.288-.712T7 17h7.1q1.575 0 2.738-1T18 13.5T16.838 11T14.1 10H7.8l1.9 1.9q.275.275.275.7t-.275.7t-.7.275t-.7-.275L4.7 9.7q-.15-.15-.213-.325T4.426 9t.063-.375T4.7 8.3l3.6-3.6q.275-.275.7-.275t.7.275t.275.7t-.275.7L7.8 8h6.3q2.425 0 4.163 1.575T20 13.5t-1.737 3.925T14.1 19z" fill="currentColor"/>"#,
};

pub static M3_ARCHIVE: Icon = Icon {
    name: "m3-archive",
    view: 24.0,
    body: r#"<path d="m12 18 4-4-1.4-1.4-1.6 1.6V10h-2v4.2l-1.6-1.6L8 14zm-7 3q-.825 0-1.412-.587T3 19V6.525q0-.35.113-.675t.337-.6L4.7 3.725q.275-.35.687-.538T6.25 3h11.5q.45 0 .863.188t.687.537l1.25 1.525q.225.275.338.6t.112.675V19q0 .825-.587 1.413T19 21zm.4-15h13.2l-.85-1H6.25zM5 8v11h14V8z" fill="currentColor"/>"#,
};

pub static M3_FOLDER_NEW: Icon = Icon {
    name: "m3-folder-new",
    view: 24.0,
    body: r#"<path d="M14 16h2v-2h2v-2h-2v-2h-2v2h-2v2h2zm-10 4q-.825 0-1.412-.587T2 18V6q0-.825.588-1.412T4 4h5.175q.4 0 .763.15t.637.425L12 6h8q.825 0 1.413.588T22 8v10q0 .825-.587 1.413T20 20zm0-2h16V8h-8.825l-2-2H4z" fill="currentColor"/>"#,
};

pub static M3_VISIBILITY: Icon = Icon {
    name: "m3-visibility",
    view: 24.0,
    body: r#"<path d="M12 16q1.875 0 3.188-1.312T16.5 11.5t-1.312-3.187T12 7T8.813 8.313T7.5 11.5t1.313 3.188T12 16m0-1.8q-1.125 0-1.912-.788T9.3 11.5t.788-1.912T12 8.8t1.913.788t.787 1.912t-.787 1.913T12 14.2m0 4.8q-3.65 0-6.65-2.037T1 11.5q1.35-3.425 4.35-5.462T12 4t6.65 2.038T23 11.5q-1.35 3.425-4.35 5.463T12 19m0-2q2.825 0 5.188-1.487T20.8 11.5q-1.25-2.525-3.613-4.012T12 6T6.813 7.488T3.2 11.5q1.25 2.525 3.613 4.013T12 17" fill="currentColor"/>"#,
};

pub static M3_VISIBILITY_OFF: Icon = Icon {
    name: "m3-visibility-off",
    view: 24.0,
    body: r#"<path d="m16.1 13.3-1.45-1.45q.225-1.175-.675-2.2t-2.325-.8L10.2 7.4q.425-.2.863-.3T12 7q1.875 0 3.188 1.313T16.5 11.5q0 .475-.1.925t-.3.875m3.2 3.15-1.45-1.4q.95-.725 1.688-1.587T20.8 11.5q-1.25-2.525-3.588-4.012T12 6q-.725 0-1.425.1T9.2 6.4L7.65 4.85q1.025-.425 2.1-.638T12 4q3.775 0 6.725 2.088T23 11.5q-.575 1.475-1.512 2.738T19.3 16.45m.5 5.65-4.2-4.15q-.875.275-1.762.413T12 18.5q-3.775 0-6.725-2.088T1 11.5q.525-1.325 1.325-2.463T4.15 7L1.4 4.2l1.4-1.4 18.4 18.4z" fill="currentColor"/>"#,
};

pub static M3_OPEN_IN_NEW: Icon = Icon {
    name: "m3-open-in-new",
    view: 24.0,
    body: r#"<path d="M5 21q-.825 0-1.412-.587T3 19V5q0-.825.588-1.412T5 3h6q.425 0 .713.288T12 4t-.288.713T11 5H5v14h14v-6q0-.425.288-.712T20 12t.713.288T21 13v6q0 .825-.587 1.413T19 21zm5.4-6.4q-.275-.275-.275-.7t.275-.7L17.6 6H15q-.425 0-.712-.288T14 5t.288-.712T15 4h5q.425 0 .713.288T21 5v5q0 .425-.288.713T20 11t-.712-.288T19 10V7.4l-7.2 7.2q-.275.275-.7.275t-.7-.275" fill="currentColor"/>"#,
};

pub static M3_SHARE: Icon = Icon {
    name: "m3-share",
    view: 24.0,
    body: r#"<path d="M18 22q-1.25 0-2.125-.875T15 19q0-.175.025-.363t.075-.337l-7.05-4.1q-.425.375-.95.588T6 15q-1.25 0-2.125-.875T3 12t.875-2.125T6 9q.575 0 1.1.213t.95.587l7.05-4.1q-.05-.15-.075-.337T15 5q0-1.25.875-2.125T18 2t2.125.875T21 5t-.875 2.125T18 8q-.575 0-1.1-.212t-.95-.588L8.9 11.3q.05.15.075.338T9 12t-.025.363t-.075.337l7.05 4.1q.425-.375.95-.587T18 16q1.25 0 2.125.875T21 19t-.875 2.125T18 22" fill="currentColor"/>"#,
};

pub static M3_FORK: Icon = Icon {
    name: "m3-fork",
    view: 24.0,
    body: r#"<path d="M14 21v-2h-1q-1.25 0-2.125-.875T10 16v-3.15l-2.6 2.6L6 14l5-5 5 5-1.4 1.45-2.6-2.6V16q0 .425.288.713T13 17h1v-2l3 3zM7 9q-1.25 0-2.125-.875T4 6t.875-2.125T7 3t2.125.875T10 6t-.875 2.125T7 9" fill="currentColor"/>"#,
};

pub static M3_DOCK_RIGHT: Icon = Icon {
    name: "m3-dock-right",
    view: 24.0,
    body: r#"<path d="M5 21q-.825 0-1.412-.587T3 19V5q0-.825.588-1.412T5 3h14q.825 0 1.413.588T21 5v14q0 .825-.587 1.413T19 21zm11-2h3V5h-3zm-2 0V5H5v14z" fill="currentColor"/>"#,
};

pub static M3_DOCK_BOTTOM: Icon = Icon {
    name: "m3-dock-bottom",
    view: 24.0,
    body: r#"<path d="M5 21q-.825 0-1.412-.587T3 19V5q0-.825.588-1.412T5 3h14q.825 0 1.413.588T21 5v14q0 .825-.587 1.413T19 21zm0-2h14v-3H5zm0-5h14V5H5z" fill="currentColor"/>"#,
};

pub static M3_OPEN_IN_FULL: Icon = Icon {
    name: "m3-open-in-full",
    view: 24.0,
    body: r#"<path d="M4 21q-.425 0-.712-.288T3 20v-6q0-.425.288-.712T4 13t.713.288T5 14v3.6L17.6 5H14q-.425 0-.712-.288T13 4t.288-.712T14 3h6q.425 0 .713.288T21 4v6q0 .425-.288.713T20 11t-.712-.288T19 10V6.4L6.4 19H10q.425 0 .713.288T11 20t-.288.713T10 21z" fill="currentColor"/>"#,
};

pub static M3_CLOSE_FULLSCREEN: Icon = Icon {
    name: "m3-close-fullscreen",
    view: 24.0,
    body: r#"<path d="m3.7 21.7-1.4-1.4 5.3-5.3H4v-2h7v7H9v-3.6zM13 11V4h2v3.6l5.3-5.3 1.4 1.4L16.4 9H20v2z" fill="currentColor"/>"#,
};

pub static M3_PSYCHOLOGY: Icon = Icon {
    name: "m3-psychology",
    view: 24.0,
    body: r#"<path d="M13 21v-2.05q-1.575-.2-2.787-1.087T8.45 15.55L6 15v-2l1.6-1.2q-.075-.375-.112-.775T7.45 10.2q0-2.85 1.888-4.775T14 3.5q2.625 0 4.563 1.75T20.5 9.8q0 1.45-.575 2.75T18.3 14.8l-.3.3V21zm2-2h1v-4.75l.8-.8q.8-.75 1.25-1.675t.45-1.975q0-1.9-1.35-3.1T14 5.5q-1.975 0-3.262 1.338T9.45 10.2q0 .425.075.875t.225.875l.25.65-1.45 1.075 1.5.35.3.75q.55 1.25 1.663 1.975T14.5 17.5H15z" fill="currentColor"/>"#,
};

pub static M3_MONITOR: Icon = Icon {
    name: "m3-monitor",
    view: 24.0,
    body: r#"<path d="M9 21q-.425 0-.712-.288T8 20t.288-.712T9 19h1v-2H4q-.825 0-1.412-.587T2 15V5q0-.825.588-1.412T4 3h16q.825 0 1.413.588T22 5v10q0 .825-.587 1.413T20 17h-6v2h1q.425 0 .713.288T16 20t-.288.713T15 21zm-5-6h16V5H4z" fill="currentColor"/>"#,
};

pub static M3_LIST: Icon = Icon {
    name: "m3-list",
    view: 24.0,
    body: r#"<path d="M9 19q-.425 0-.712-.288T8 18t.288-.712T9 17h11q.425 0 .713.288T21 18t-.288.713T20 19zm0-6q-.425 0-.712-.288T8 12t.288-.712T9 11h11q.425 0 .713.288T21 12t-.288.713T20 13zm0-6q-.425 0-.712-.288T8 6t.288-.712T9 5h11q.425 0 .713.288T21 6t-.288.713T20 7zM4.5 19.5q-.625 0-1.062-.437T3 18t.438-1.062T4.5 16.5t1.063.438T6 18t-.437 1.063T4.5 19.5m0-6q-.625 0-1.062-.437T3 12t.438-1.062T4.5 10.5t1.063.438T6 12t-.437 1.063T4.5 13.5m0-6q-.625 0-1.062-.437T3 6t.438-1.062T4.5 4.5t1.063.438T6 6t-.437 1.063T4.5 7.5" fill="currentColor"/>"#,
};

pub static M3_ZOOM_IN: Icon = Icon {
    name: "m3-zoom-in",
    view: 24.0,
    body: r#"<path d="M19.6 21 13.3 14.7q-.75.6-1.725.95T9.5 16q-2.725 0-4.612-1.888T3 9.5t1.888-4.612T9.5 3t4.613 1.888T16 9.5q0 1.1-.35 2.075T14.7 13.3l6.3 6.3zM9.5 14q1.875 0 3.188-1.312T14 9.5t-1.312-3.187T9.5 5T6.313 6.313T5 9.5t1.313 3.188T9.5 14m-1-2v-1.5H7v-2h1.5V7h2v1.5H12v2h-1.5V12z" fill="currentColor"/>"#,
};

pub static M3_ZOOM_OUT: Icon = Icon {
    name: "m3-zoom-out",
    view: 24.0,
    body: r#"<path d="M19.6 21 13.3 14.7q-.75.6-1.725.95T9.5 16q-2.725 0-4.612-1.888T3 9.5t1.888-4.612T9.5 3t4.613 1.888T16 9.5q0 1.1-.35 2.075T14.7 13.3l6.3 6.3zM9.5 14q1.875 0 3.188-1.312T14 9.5t-1.312-3.187T9.5 5T6.313 6.313T5 9.5t1.313 3.188T9.5 14M7 10.5v-2h5v2z" fill="currentColor"/>"#,
};

pub static M3_REMOVE: Icon = Icon {
    name: "m3-remove",
    view: 24.0,
    body: r#"<path d="M6 13q-.425 0-.712-.288T5 12t.288-.712T6 11h12q.425 0 .713.288T19 12t-.288.713T18 13z" fill="currentColor"/>"#,
};

pub static M3_CLOUD_UPLOAD: Icon = Icon {
    name: "m3-cloud-upload",
    view: 24.0,
    body: r#"<path d="M6.5 20q-2.275 0-3.887-1.575T1 14.575q0-1.95 1.175-3.475T5.25 9.15q.625-2.3 2.5-3.725T12 4q2.925 0 4.963 2.038T19 11q1.725.2 2.863 1.488T23 15.5q0 1.875-1.312 3.188T18.5 20H13v-7.15l1.6 1.55L16 13l-4-4-4 4 1.4 1.4 1.6-1.55V20z" fill="currentColor"/>"#,
};

pub static M3_SHIELD: Icon = Icon {
    name: "m3-shield",
    view: 24.0,
    body: r#"<path d="M12 22q-3.475-.875-5.738-3.988T4 11.1V5l8-3 8 3v6.1q0 3.8-2.262 6.913T12 22m0-2.1q2.6-.825 4.3-3.3t1.7-5.5V6.375l-6-2.25-6 2.25V11.1q0 3.025 1.7 5.5t4.3 3.3" fill="currentColor"/>"#,
};

pub static M3_WIDGETS: Icon = Icon {
    name: "m3-widgets",
    view: 24.0,
    body: r#"<path d="M16.65 13 11 7.35 16.65 1.7l5.65 5.65zM3 11V3h8v8zm10 10v-8h8v8zM3 21v-8h8v8zm2-12h4V5H5zm11.675 1.15L19.5 7.35 16.675 4.5 13.85 7.35zM15 19h4v-4h-4zM5 19h4v-4H5z" fill="currentColor"/>"#,
};

pub static M3_ARROW_FORWARD: Icon = Icon {
    name: "m3-arrow-forward",
    view: 24.0,
    body: r#"<path d="M16.175 13H5q-.425 0-.712-.288T4 12t.288-.712T5 11h11.175l-4.9-4.9q-.3-.3-.288-.7t.313-.7q.3-.275.7-.288t.7.288l6.6 6.6q.15.15.213.325t.062.375t-.062.375t-.213.325l-6.6 6.6q-.275.275-.687.275T11.3 19.3q-.3-.3-.3-.712t.3-.713z" fill="currentColor"/>"#,
};

pub static M3_UNFOLD_MORE: Icon = Icon {
    name: "m3-unfold-more",
    view: 24.0,
    body: r#"<path d="M12 18.175 15.175 15 16.6 16.425 12 21l-4.6-4.575L8.825 15zm0-12.35L8.825 9 7.4 7.575 12 3l4.6 4.575L15.175 9z" fill="currentColor"/>"#,
};

pub static M3_WRAP_TEXT: Icon = Icon {
    name: "m3-wrap-text",
    view: 24.0,
    body: r#"<path d="M4 19v-2h6v2zm0-12V5h16v2zm11.2 14-3.2-3.2 3.2-3.2 1.4 1.4-.8.8H17q.825 0 1.413-.587T19 15t-.587-1.412T17 13H4v-2h13q1.65 0 2.825 1.175T21 15t-1.175 2.825T17 19h-1.2l.8.8z" fill="currentColor"/>"#,
};

pub static M3_RATE_REVIEW: Icon = Icon {
    name: "m3-rate-review",
    view: 24.0,
    body: r#"<path d="M6 14h2.45l6.875-6.875-2.45-2.45L6 11.55zm10.025-7.575.725-.725q.3-.3.3-.712t-.3-.713l-1.025-1.025q-.3-.3-.712-.3t-.713.3l-.725.725zM10.5 14H18v-2h-5.5zM2 22V4q0-.825.588-1.412T4 2h16q.825 0 1.413.588T22 4v12q0 .825-.587 1.413T20 18H6zm3.15-6H20V4H4v13.125z" fill="currentColor"/>"#,
};

/// Returns `m3` when Material You skin is active, otherwise `default`.
#[inline]
pub fn pick(m3: &'static Icon, default: &'static Icon) -> &'static Icon {
    if is_material_you() { m3 } else { default }
}

/// Looks up a Material Symbols Rounded icon by a standard OpenCode / plugin icon name.
pub fn by_name(name: &str) -> Option<&'static Icon> {
    match name {
        "edit" | "edit-small-2" | "pencil-line" | "square-pen" | "new-session" | "new-session-active" => Some(&M3_EDIT_SQUARE),
        "home" | "sessions-stack" => Some(&M3_HOME),
        "magnifying-glass" | "magnifying-glass-menu" | "search" => Some(&M3_SEARCH),
        "clock" | "automations" | "schedule" => Some(&M3_SCHEDULE),
        "menu" | "hamburger" | "bars" => Some(&M3_MENU),
        "layout-left" | "layout-left-partial" | "layout-left-full" | "sidebar" | "sidebar-active" | "panel-left" | "dock-left" => Some(&M3_DOCK_LEFT),
        "layout-right" | "layout-right-partial" | "layout-right-full" => Some(&M3_DOCK_RIGHT),
        "layout-bottom" | "layout-bottom-partial" | "layout-bottom-full" => Some(&M3_DOCK_BOTTOM),
        "sliders" | "outline-sliders" | "sliders-horizontal" | "tune" | "preferences" => Some(&M3_TUNE),
        "appearance" | "palette" | "paintbrush" => Some(&M3_PALETTE),
        "notifications" | "bell" => Some(&M3_NOTIFICATIONS),
        "keyboard" | "shortcuts" => Some(&M3_KEYBOARD),
        "providers" | "cpu" | "memory" => Some(&M3_MEMORY),
        "models" | "sparkles" | "auto-awesome" | "post-skill" => Some(&M3_AUTO_AWESOME),
        "extensions" | "puzzle" | "plugin" | "plugins" | "mcp" => Some(&M3_EXTENSION),
        "folder" | "projects" | "workspace" | "workspace-isolated" => Some(&M3_FOLDER),
        "folder-add-left" | "workspace-new" => Some(&M3_FOLDER_NEW),
        "outline-worktree" | "worktrees" | "git-branch" | "branch" | "branch-out" => Some(&M3_ACCOUNT_TREE),
        "fork" => Some(&M3_FORK),
        "server" | "servers" | "dns" => Some(&M3_DNS),
        "flask" | "experimental" | "science" => Some(&M3_SCIENCE),
        "info" | "about" => Some(&M3_INFO),
        "help" | "help-bold" => Some(&M3_HELP),
        "globe" | "browser" | "language" => Some(&M3_LANGUAGE),
        "devices" | "pairing" | "smartphone" | "outline-pair" => Some(&M3_DEVICES),
        "monitor" => Some(&M3_MONITOR),
        "wallpaper" | "image" | "photo" | "outline-photo" => Some(&M3_WALLPAPER),
        "arrow-left" | "arrow-back" => Some(&M3_ARROW_BACK),
        "arrow-right" | "arrow-forward" => Some(&M3_ARROW_FORWARD),
        "chevron-right" | "chevron-double-right" => Some(&M3_CHEVRON_RIGHT),
        "chevron-down" | "fill-triangle-down" => Some(&M3_EXPAND_MORE),
        "chevron-grabber-vertical" | "selector" => Some(&M3_UNFOLD_MORE),
        "xmark" | "xmark-small" | "outline-xmark" | "close" | "dialog-close" => Some(&M3_CLOSE),
        "plus" | "plus-small" | "add" | "grid-plus" => Some(&M3_ADD),
        "minus" | "dash" => Some(&M3_REMOVE),
        "check" | "check-small" => Some(&M3_CHECK),
        "circle-check" | "circle-check-bold" => Some(&M3_CHECK_CIRCLE),
        "circle-x" | "circle-xmark" => Some(&M3_CANCEL),
        "circle-ban-sign" | "circle-ban-sign-bold" => Some(&M3_BLOCK),
        "warning" | "warning-bold" | "outline-hexagonal-warning" => Some(&M3_WARNING),
        "circle-exclamation" | "error" => Some(&M3_ERROR),
        "outline-dots" | "dots" | "more" => Some(&M3_MORE_HORIZ),
        "arrow-up" | "send" => Some(&M3_ARROW_UPWARD),
        "arrow-up-right" | "outline-arrow-up-right" | "square-arrow-top-right" | "outline-arrow-to-corner-top-right" => Some(&M3_OPEN_IN_NEW),
        "stop" => Some(&M3_STOP),
        "outline-trash" | "trash" | "delete" => Some(&M3_DELETE),
        "copy" | "outline-copy" => Some(&M3_CONTENT_COPY),
        "reset" | "refresh" => Some(&M3_REFRESH),
        "outline-undo" | "arrow-undo-down" | "undo" | "enter" => Some(&M3_UNDO),
        "archive" => Some(&M3_ARCHIVE),
        "terminal" | "terminal-active" | "console" | "outline-console" => Some(&M3_TERMINAL),
        "settings" | "settings-gear" | "gear" => Some(&M3_SETTINGS),
        "book-open" => Some(&M3_BOOK_OPEN),
        "checklist" | "task" | "outline-list-changelog" => Some(&M3_CHECKLIST),
        "bullet-list" => Some(&M3_LIST),
        "moon" | "dark" => Some(&M3_DARK_MODE),
        "sun" | "light" => Some(&M3_LIGHT_MODE),
        "bolt" | "zap" | "flash" | "quick-actions" => Some(&M3_BOLT),
        "code" | "code-lines" | "code-slash" | "outline-code-brackets" | "brackets" | "diff" => Some(&M3_CODE),
        "chat" | "message" | "speech-bubble" | "comment" | "prompt" => Some(&M3_CHAT),
        "review" | "review-active" => Some(&M3_RATE_REVIEW),
        "star" | "favorite" => Some(&M3_STAR),
        "pin" | "thumbtack" => Some(&M3_PIN),
        "file" | "file-document" | "file-tree" | "file-tree-active" | "open-file" | "document" | "page" | "file-text" => Some(&M3_FILE),
        "shapes" | "shape" | "category" | "components" | "cube" | "dot-grid" | "select-element" => Some(&M3_WIDGETS),
        "play" | "run" => Some(&M3_PLAY),
        "filter" | "funnel" => Some(&M3_FILTER),
        "link" | "chain" | "external-link" => Some(&M3_LINK),
        "share" => Some(&M3_SHARE),
        "download" | "arrow-down-to-line" | "import" => Some(&M3_DOWNLOAD),
        "cloud-upload" => Some(&M3_CLOUD_UPLOAD),
        "lock" | "key" => Some(&M3_LOCK),
        "shield" | "security" => Some(&M3_SHIELD),
        "eye" | "outline-eye" | "glasses" => Some(&M3_VISIBILITY),
        "outline-eye-slash" => Some(&M3_VISIBILITY_OFF),
        "expand" | "outline-expand" => Some(&M3_OPEN_IN_FULL),
        "collapse" => Some(&M3_CLOSE_FULLSCREEN),
        "brain" | "outline-brain" => Some(&M3_PSYCHOLOGY),
        "outline-magnifier-plus" => Some(&M3_ZOOM_IN),
        "outline-magnifier-minus" => Some(&M3_ZOOM_OUT),
        "text-wrap" => Some(&M3_WRAP_TEXT),
        "m3-pill" => Some(&M3_SHAPE_PILL),
        "m3-cookie" => Some(&M3_SHAPE_COOKIE),
        "m3-squircle" | "layers" => Some(&M3_SHAPE_SQUIRCLE),
        "m3-clover" => Some(&M3_SHAPE_CLOVER),
        "chevron-left" => Some(&M3_CHEVRON_LEFT),
        _ => None,
    }
}

/// Maps any standard `rune::Icon` to its Material Symbols Rounded counterpart when Material You is active.
#[inline]
pub fn map_icon(default: &'static Icon) -> &'static Icon {
    if !is_material_you() {
        return default;
    }
    by_name(default.name).unwrap_or(default)
}
