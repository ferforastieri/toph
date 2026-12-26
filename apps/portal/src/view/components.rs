use super::*;

pub const CLASS_CHOOSER: &str = "grid grid-cols-9 gap-2 max-[1050px]:grid-cols-3 max-[520px]:gap-1";
pub const NAV_ITEM: &str = "toph-nav-item z-10 grid min-h-12 w-[clamp(114px,10.8vw,166px)] shrink-0 place-items-center px-3";
pub const NAV_MENU_LINK: &str = "toph-nav-item grid min-h-11 w-[210px] place-items-center px-6";

pub fn button_class(variant: &str, large: bool) -> String {
    let mut class = String::from(
        "toph-button inline-flex min-h-16 min-w-[min(250px,100%)] items-center justify-center gap-3 px-[clamp(2rem,12%,3rem)] py-4 font-display text-[.8rem] enabled:active:translate-y-px disabled:cursor-not-allowed",
    );
    if large {
        class.push_str(" min-h-[70px] min-w-[min(300px,100%)] text-[clamp(.78rem,1vw,.94rem)]");
    }
    class.push_str(" toph-button--");
    class.push_str(variant);
    class
}

pub fn alert_class(kind: &str) -> String {
    let base = "px-5 py-3 text-sm [clip-path:polygon(8px_0,100%_0,100%_calc(100%-8px),calc(100%-8px)_100%,0_100%,0_8px)]";
    if kind == "success" {
        format!("{base} bg-jade/10 text-[#d7f8e4] shadow-[inset_0_0_0_1px_#28b96f]")
    } else {
        format!("{base} bg-danger/15 text-[#ffd5da] shadow-[inset_0_0_0_1px_#a85c65]")
    }
}

pub fn section_title_plaque(
    title: String,
    title_id: Option<&str>,
    description: Option<String>,
) -> AnyView {
    let id_attr = title_id.unwrap_or("").to_string();
    view! {
        <header class="mx-auto w-full max-w-[1220px] text-center">
            <div class="mx-auto flex w-full items-center justify-center overflow-hidden">
                <div class="min-w-0 flex-1">
                    <img class="h-auto w-full object-contain object-right" src="/media/controls/rail.svg" alt="" width="900" height="92" aria-hidden="true" />
                </div>
                <div class="toph-plaque z-10 -mx-1 h-[clamp(66px,8vw,96px)] w-[clamp(250px,34vw,430px)] shrink-0">
                    <div class="absolute inset-x-[17%] inset-y-[20%] flex items-center justify-center [text-shadow:0_2px_4px_#010d0b,0_0_10px_#010d0b]">
                        <h2 id=id_attr class="font-display text-[clamp(.92rem,1.75vw,1.45rem)] font-semibold uppercase leading-none tracking-[.04em] text-[#f8f1d7]">{title}</h2>
                    </div>
                </div>
                <div class="min-w-0 flex-1">
                    <img class="h-auto w-full -scale-x-100 object-contain object-right" src="/media/controls/rail.svg" alt="" width="900" height="92" aria-hidden="true" />
                </div>
            </div>
            {description.map(|text| view! {
                <p class="mx-auto mt-1 max-w-3xl text-balance px-5 text-lg font-medium leading-7 text-[#f4f1e5] [text-shadow:0_2px_4px_#021713,0_0_10px_#021713]">{text}</p>
            })}
        </header>
    }
    .into_any()
}

pub fn alert(kind: &str, text: String, role: &'static str) -> AnyView {
    view! {
        <p class=alert_class(kind) role=role>{text}</p>
    }
    .into_any()
}
