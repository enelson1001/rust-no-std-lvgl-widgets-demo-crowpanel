use crate::{display::Screen, lvgl_sys};
use core::ffi::CStr;
use core::ffi::c_char;
use core::fmt::Write;
use core::sync::atomic::{AtomicBool, AtomicPtr, AtomicU32, Ordering};
use heapless::String;
use lvgl_sys::*;

use static_cell::StaticCell;

use esp_println::println;

/*******************************************************************************************
 *  CONSTANTS  - most of theses are used to reduce typing
 ******************************************************************************************/
const LV_HOR_RES: i32 = 800;
const LV_VER_RES: i32 = 480;

const TRUE: bool_ = 1;

const GRID_FR1: lv_coord_t = (LV_COORD_MAX - 100 + 1) as i16;
const GRID_FR2: lv_coord_t = (LV_COORD_MAX - 100 + 2) as i16;
const GRID_LAST: lv_coord_t = LV_GRID_TEMPLATE_LAST as i16;
const GRID_CTNT: lv_coord_t = LV_GRID_CONTENT as i16;

const GA_START: lv_grid_align_t = lv_grid_align_t_LV_GRID_ALIGN_START;
const GA_STRETCH: lv_grid_align_t = lv_grid_align_t_LV_GRID_ALIGN_STRETCH;
const GA_CENTER: lv_grid_align_t = lv_grid_align_t_LV_GRID_ALIGN_CENTER;
const GA_END: lv_grid_align_t = lv_grid_align_t_LV_GRID_ALIGN_END;

const EVT_ALL: lv_event_code_t = lv_event_code_t_LV_EVENT_ALL;
const EVT_CLICKED: lv_event_code_t = lv_event_code_t_LV_EVENT_CLICKED;
const EVT_FOCUSED: lv_event_code_t = lv_event_code_t_LV_EVENT_FOCUSED;
const EVT_DEFOCUSED: lv_event_code_t = lv_event_code_t_LV_EVENT_DEFOCUSED;
const EVT_READY: lv_event_code_t = lv_event_code_t_LV_EVENT_READY;
const EVT_CANCEL: lv_event_code_t = lv_event_code_t_LV_EVENT_CANCEL;
const EVT_VALUE_CHANGED: lv_event_code_t = lv_event_code_t_LV_EVENT_VALUE_CHANGED;
const EVT_DRAW_PART_END: lv_event_code_t = lv_event_code_t_LV_EVENT_DRAW_PART_END;
const EVT_REFR_EXT_DRAW_SIZE: lv_event_code_t = lv_event_code_t_LV_EVENT_REFR_EXT_DRAW_SIZE;
const EVT_PRESSED: lv_event_code_t = lv_event_code_t_LV_EVENT_PRESSED;
const EVT_RELEASED: lv_event_code_t = lv_event_code_t_LV_EVENT_RELEASED;
const EVT_DRAW_PART_BEGIN: lv_event_code_t = lv_event_code_t_LV_EVENT_DRAW_PART_BEGIN;

const COLOR_WHITE: lv_color_t = color_from_rgb(0xFF, 0xFF, 0xFF);
const COLOR_BLACK: lv_color_t = color_from_rgb(0x00, 0x00, 0x00);

const PALETTE_RED: lv_palette_t = lv_palette_t_LV_PALETTE_RED;
const PALETTE_GREEN: lv_palette_t = lv_palette_t_LV_PALETTE_GREEN;
const PALETTE_BLUE: lv_palette_t = lv_palette_t_LV_PALETTE_BLUE;
const PALETTE_PURPLE: lv_palette_t = lv_palette_t_LV_PALETTE_PURPLE;
const PALETTE_ORANGE: lv_palette_t = lv_palette_t_LV_PALETTE_ORANGE;
const PALETTE_GREY: lv_palette_t = lv_palette_t_LV_PALETTE_GREY;
const PALETTE_TEAL: lv_palette_t = lv_palette_t_LV_PALETTE_TEAL;
const PALETTE_BLUE_GREY: lv_palette_t = lv_palette_t_LV_PALETTE_BLUE_GREY;

const FA_CENTER: lv_flex_align_t = lv_flex_align_t_LV_FLEX_ALIGN_CENTER;
const FA_SPACE_EVENLY: lv_flex_align_t = lv_flex_align_t_LV_FLEX_ALIGN_SPACE_EVENLY;

const FF_ROW: lv_flex_flow_t = lv_flex_flow_t_LV_FLEX_FLOW_ROW;
const FF_COLUMN: lv_flex_flow_t = lv_flex_flow_t_LV_FLEX_FLOW_COLUMN;
const FF_ROW_WRAP: lv_flex_flow_t = lv_flex_flow_t_LV_FLEX_FLOW_ROW_WRAP;

const TYPE_KEYPAD: lv_indev_type_t = lv_indev_type_t_LV_INDEV_TYPE_KEYPAD;
const TYPE_POINTER: lv_indev_type_t = lv_indev_type_t_LV_INDEV_TYPE_POINTER;

const ANIM_OFF: lv_anim_enable_t = lv_anim_enable_t_LV_ANIM_OFF;

const LV_COORD_TYPE_SHIFT: u32 = 13;
const LV_COORD_TYPE_SPEC: i16 = (1 << LV_COORD_TYPE_SHIFT) as i16;

/*******************************************************************************************
 *  STATICS STORAGE FOR LVGL OBJECTS
 ******************************************************************************************/
// Main grid descrptors
#[unsafe(link_section = ".data")]
static MAIN_GRID_COLS: [lv_coord_t; 3] = [GRID_FR1, GRID_FR1, GRID_LAST];

#[unsafe(link_section = ".data")]
static MAIN_GRID_ROWS: [lv_coord_t; 3] = [GRID_CTNT, GRID_CTNT, GRID_LAST];

#[unsafe(link_section = ".data")]
static GRID_1_COL: [lv_coord_t; 7] = [
    GRID_CTNT, 5, GRID_CTNT, GRID_FR2, GRID_FR1, GRID_FR1, GRID_LAST,
];
#[unsafe(link_section = ".data")]
static GRID_1_ROW: [lv_coord_t; 6] = [GRID_CTNT, GRID_CTNT, 10, GRID_CTNT, GRID_CTNT, GRID_LAST];

#[unsafe(link_section = ".data")]
static GRID_2_COL: [lv_coord_t; 3] = [GRID_FR1, GRID_FR1, GRID_LAST];

// Row 1: Title, Row 2: Seperator:5, Row 3: Box Title, Row 4: Boxes:30, Row 5: Seperator:5
// Row 6: Box Title, Row 7: Boxes:30
#[unsafe(link_section = ".data")]
static GRID_2_ROW: [lv_coord_t; 8] = [GRID_CTNT, 5, GRID_CTNT, 30, 5, GRID_CTNT, 30, GRID_LAST];

// --- analytics grid descriptors  ---
#[unsafe(link_section = ".data")]
static CHART_GRID_COLS: [lv_coord_t; 3] = [20, GRID_FR1, GRID_LAST];

#[unsafe(link_section = ".data")]
static CHART_GRID_ROWS: [lv_coord_t; 4] = [GRID_CTNT, GRID_FR1, 10, GRID_LAST];

// --- create meter box grid descriptors ---
#[unsafe(link_section = ".data")]
static METER_BOX_GRID_COLS: [i16; 3] = [GRID_CTNT, GRID_FR1, GRID_LAST];

// --- meter box row descriptors ---
// Row:0 - Title, Row:1 - Meter, Row:2 - Bullet 1, Row:3 - Bullet 2, Row:4 - Bullet 3
#[unsafe(link_section = ".data")]
static METER_BOX_GRID_ROWS: [i16; 6] = [
    GRID_CTNT, GRID_CTNT, GRID_CTNT, GRID_CTNT, GRID_CTNT, GRID_LAST,
];

// --- create shop grid descriptors ---
#[unsafe(link_section = ".data")]
static SHOP_GRID_COLS: [i16; 3] = [GRID_FR1, GRID_FR1, GRID_LAST];

// --- shop row descriptors ---
// Row:0 - Title, Row:1 - Sub Title, Row:2 - Spacer, Row:3 - Amount, Row:4 - Hint
#[unsafe(link_section = ".data")]
static SHOP_GRID_ROWS: [i16; 6] = [GRID_CTNT, GRID_CTNT, 20, GRID_CTNT, GRID_CTNT, GRID_LAST];

// --- create shop item grid descriptors ---
#[unsafe(link_section = ".data")]
// Col:0 - image, Col1: - name, Col2: - category, Col3: - price
static SHOP_ITEM_GRID_COLS: [i16; 5] = [GRID_CTNT, 5, GRID_FR1, GRID_FR1, GRID_LAST];

// --- shop item row descriptors ---
//  Three shop items in shop_item_grid
#[unsafe(link_section = ".data")]
static SHOP_ITEM_GRID_ROWS: [i16; 3] = [GRID_FR1, GRID_FR1, GRID_LAST];

static FONT_LARGE: AtomicPtr<lv_font_t> = AtomicPtr::new(core::ptr::null_mut());
static FONT_NORMAL: AtomicPtr<lv_font_t> = AtomicPtr::new(core::ptr::null_mut());
static TAB_VIEW_PTR: AtomicPtr<lv_obj_t> = AtomicPtr::new(core::ptr::null_mut());
static CHART1_PTR: AtomicPtr<lv_obj_t> = AtomicPtr::new(core::ptr::null_mut());
static CHART2_PTR: AtomicPtr<lv_obj_t> = AtomicPtr::new(core::ptr::null_mut());
static CHART3_PTR: AtomicPtr<lv_obj_t> = AtomicPtr::new(core::ptr::null_mut());
static SER1_PTR: AtomicPtr<lv_chart_series_t> = AtomicPtr::new(core::ptr::null_mut());
static SER2_PTR: AtomicPtr<lv_chart_series_t> = AtomicPtr::new(core::ptr::null_mut());
static SER3_PTR: AtomicPtr<lv_chart_series_t> = AtomicPtr::new(core::ptr::null_mut());
static SER4_PTR: AtomicPtr<lv_chart_series_t> = AtomicPtr::new(core::ptr::null_mut());
static CALENDAR_PTR: AtomicPtr<lv_obj_t> = AtomicPtr::new(core::ptr::null_mut());
static METER1_PTR: AtomicPtr<lv_obj_t> = AtomicPtr::new(core::ptr::null_mut());
static METER2_PTR: AtomicPtr<lv_obj_t> = AtomicPtr::new(core::ptr::null_mut());
static METER3_PTR: AtomicPtr<lv_obj_t> = AtomicPtr::new(core::ptr::null_mut());
static METER2_TIMER: AtomicPtr<lv_timer_t> = AtomicPtr::new(core::ptr::null_mut());
static DOWN1: AtomicBool = AtomicBool::new(false);
static DOWN2: AtomicBool = AtomicBool::new(false);
static DOWN3: AtomicBool = AtomicBool::new(false);
static SESSION_DESKTOP: AtomicU32 = AtomicU32::new(1000);
static SESSION_TABLET: AtomicU32 = AtomicU32::new(1000);
static SESSION_MOBILE: AtomicU32 = AtomicU32::new(1000);

#[unsafe(link_section = ".data")]
static METER2_INDIC: [AtomicPtr<lv_meter_indicator_t>; 3] = [
    AtomicPtr::new(core::ptr::null_mut()),
    AtomicPtr::new(core::ptr::null_mut()),
    AtomicPtr::new(core::ptr::null_mut()),
];

#[unsafe(link_section = ".data")]
static PALETTE: [lv_palette_t; 7] = [
    PALETTE_BLUE,
    PALETTE_GREEN,
    PALETTE_BLUE_GREY,
    PALETTE_ORANGE,
    PALETTE_RED,
    PALETTE_PURPLE,
    PALETTE_TEAL,
];

#[unsafe(link_section = ".data")]
static MONTHS_ABBR: [&core::ffi::CStr; 12] = [
    c"Jan", c"Feb", c"Mar", c"Apr", c"May", c"Jun", c"Jul", c"Aug", c"Sep", c"Oct", c"Nov", c"Dec",
];

#[unsafe(link_section = ".data")]
static MONTHS_ROMAN: [&core::ffi::CStr; 12] = [
    c"I", c"II", c"III", c"IV", c"V", c"VI", c"VII", c"VIII", c"IX", c"X", c"XI", c"XII",
];

#[unsafe(link_section = ".data")]
static DEVICES: [u32; 10] = [32, 43, 21, 56, 29, 36, 19, 25, 62, 35];

#[unsafe(link_section = ".data")]
static CLOTHES: [u32; 10] = [12, 19, 23, 31, 27, 32, 32, 11, 21, 32];

#[unsafe(link_section = ".data")]
static SERVICES: [u32; 10] = [56, 38, 56, 13, 44, 32, 49, 64, 17, 33];

static STYLES_CELL: StaticCell<DemoPageStyles> = StaticCell::new();
static STYLES_PTR: AtomicPtr<DemoPageStyles> = AtomicPtr::new(core::ptr::null_mut());
pub struct DemoPageStyles {
    pub style_title: lv_style_t,
    pub style_text_muted: lv_style_t,
    pub style_icon: lv_style_t,
    pub style_bullet: lv_style_t,
}

impl DemoPageStyles {
    pub fn init_in_place(&mut self) {
        unsafe {
            // Initialize style_title
            lv_style_init(&mut self.style_title);
            let font_large = FONT_LARGE.load(Ordering::Relaxed) as *const lv_font_t;
            if !font_large.is_null() {
                lv_style_set_text_font(&mut self.style_title, FONT_LARGE.load(Ordering::Relaxed));
            }

            // Initialize style_text_muted
            lv_style_init(&mut self.style_text_muted);
            lv_style_set_text_opa(&mut self.style_text_muted, LV_OPA_50 as u8);

            // Initialize style_icon
            lv_style_init(&mut self.style_icon);
            let icon_color = lv_theme_get_color_primary(core::ptr::null_mut());
            lv_style_set_text_color(&mut self.style_icon, icon_color);
            if !font_large.is_null() {
                lv_style_set_text_font(&mut self.style_icon, font_large);
            }

            // Initialize style_bullet
            lv_style_init(&mut self.style_bullet);
            lv_style_set_radius(&mut self.style_bullet, LV_RADIUS_CIRCLE as i16);
            lv_style_set_border_width(&mut self.style_bullet, 0);
        }
    }
}

pub fn get_styles() -> &'static mut DemoPageStyles {
    let ptr = STYLES_PTR.load(Ordering::Relaxed);
    if !ptr.is_null() {
        return unsafe { &mut *ptr };
    }

    unsafe {
        // 1. Create the blank struct in the permanent StaticCell
        let s = STYLES_CELL.init(core::mem::zeroed());

        // 2. Initialize it while it is already in its final home
        s.init_in_place();

        // 3. Store the pointer for future calls
        STYLES_PTR.store(s, Ordering::Relaxed);
        s
    }
}

pub struct WidgetsDemoPage {}

impl WidgetsDemoPage {
    pub fn new(screen: Screen) -> Self {
        let s = get_styles();

        unsafe {
            // --- Get pointer to the screen ---
            let screen_ptr = screen.as_ptr();

            let tab_h = 70;
            let font_large = &lv_font_montserrat_24;
            FONT_LARGE.store(font_large as *const _ as *mut _, Ordering::Relaxed);

            let font_normal = &lv_font_montserrat_16;
            FONT_NORMAL.store(font_normal as *const _ as *mut _, Ordering::Relaxed);

            lv_theme_default_init(
                core::ptr::null_mut(),
                lv_palette_main(PALETTE_BLUE),
                lv_palette_main(PALETTE_GREY),
                LV_THEME_DEFAULT_DARK as i32,
                font_normal,
            );

            let tab_view = lv_tabview_create(screen_ptr, LV_DIR_TOP as u8, tab_h);
            TAB_VIEW_PTR.store(tab_view, Ordering::Relaxed);

            lv_obj_set_style_text_font(screen_ptr, font_normal, 0);

            let tab_btns = lv_tabview_get_tab_btns(tab_view);
            lv_obj_set_style_pad_left(tab_btns, (LV_HOR_RES / 2) as i16, 0);
            let logo = lv_img_create(tab_btns);

            let img_src = core::ptr::addr_of!(img_lvgl_logo) as *const _;
            lv_img_set_src(logo, img_src);
            let img_x_ofs = LV_ALIGN_LEFT_MID as u8;
            let img_y_ofs = (-LV_HOR_RES / 2 + 25) as i16;
            lv_obj_align(logo, img_x_ofs, img_y_ofs, 0);

            let label = lv_label_create(tab_btns);
            lv_obj_add_style(label, &mut s.style_title, 0);
            lv_label_set_text(label, c"LVGL v8".as_ptr());
            lv_obj_align_to(label, logo, LV_ALIGN_OUT_RIGHT_TOP as u8, 10, 0);

            let label = lv_label_create(tab_btns);
            lv_label_set_text(label, c"Widgets Demo".as_ptr());
            lv_obj_add_style(label, &mut s.style_text_muted, 0);
            lv_obj_align_to(label, logo, LV_ALIGN_OUT_RIGHT_BOTTOM as u8, 10, 0);

            let tab1 = lv_tabview_add_tab(tab_view, c"Profile".as_ptr());
            let tab2 = lv_tabview_add_tab(tab_view, c"Analytics".as_ptr());
            let tab3 = lv_tabview_add_tab(tab_view, c"Shop".as_ptr());

            let tabs = [tab1, tab2, tab3];
            for tab in tabs {
                // 1. Stop the "bounce" past the edges
                lv_obj_clear_flag(tab, LV_OBJ_FLAG_SCROLL_ELASTIC);

                // 2. Stop the "throw" momentum that causes jumpiness
                //lv_obj_clear_flag(tab, LV_OBJ_FLAG_SCROLL_MOMENTUM);

                // 3. Keep the scroll contained to this tab only
                //lv_obj_clear_flag(tab, LV_OBJ_FLAG_SCROLL_CHAIN_VER);

                // 4. Ensure snapping is off unless you specifically want "Scroll One"
                lv_obj_set_scroll_snap_y(tab, LV_SCROLL_SNAP_NONE as u8);
            }

            println!("creating profile");
            profile_create(tab1, screen_ptr);

            println!("creating analytics");
            analytics_create(tab2);

            println!("creating shop");
            shop_create(tab3);

            println!("creating color changer");
            color_changer_create(tab_view);

            Self {}
        }
    }
}

fn profile_create(parent: *mut lv_obj_t, act_screen: *mut lv_obj_t) {
    let s = get_styles();

    unsafe {
        let style_title = &mut s.style_title;
        let style_text_muted = &mut s.style_text_muted;
        let style_icon = &mut s.style_icon;

        // Get the styles need for the profile page
        let panel1 = lv_obj_create(parent);
        lv_obj_set_height(panel1, lv_size_content());

        let avatar = lv_img_create(panel1);
        lv_img_set_src(
            avatar,
            &img_demo_widgets_avatar as *const lv_img_dsc_t as *const core::ffi::c_void,
        );

        let name = lv_label_create(panel1);
        lv_label_set_text(name, c"Elena Smith".as_ptr());
        lv_obj_add_style(name, style_title, 0);

        let dsc = lv_label_create(panel1);
        lv_obj_add_style(dsc, style_text_muted, 0);
        let dsc_text_ptr =
            c"This is a short description of me. Take a look at my profile!".as_ptr();
        lv_label_set_text(dsc, dsc_text_ptr);
        lv_label_set_long_mode(dsc, LV_LABEL_LONG_WRAP as u8);

        let email_icn = lv_label_create(panel1);
        lv_obj_add_style(email_icn, style_icon, 0);
        lv_label_set_text(email_icn, LV_SYMBOL_ENVELOPE.as_ptr() as *const _);

        let email_label = lv_label_create(panel1);
        lv_label_set_text(email_label, c"elena@smith.com".as_ptr());

        let call_icn = lv_label_create(panel1);
        lv_obj_add_style(call_icn, style_icon, 0);
        lv_label_set_text(call_icn, LV_SYMBOL_CALL.as_ptr() as *const _);

        let call_label = lv_label_create(panel1);
        lv_label_set_text(call_label, c"+79 246 123 4567".as_ptr());

        let log_out_btn = lv_btn_create(panel1);
        lv_obj_set_height(log_out_btn, lv_size_content());

        let label = lv_label_create(log_out_btn);
        lv_label_set_text(label, c"Log out".as_ptr());
        lv_obj_align(label, LV_ALIGN_CENTER as u8, 0, 0);

        let invite_btn = lv_btn_create(panel1);
        lv_obj_add_state(invite_btn, LV_STATE_DISABLED as u16);
        lv_obj_set_height(invite_btn, lv_size_content());

        let label = lv_label_create(invite_btn);
        lv_label_set_text(label, c"Invite".as_ptr());
        lv_obj_align(label, LV_ALIGN_CENTER as u8, 0, 0);

        // -- Create Keyboard --
        let kb = lv_keyboard_create(act_screen);
        lv_obj_add_flag(kb, LV_OBJ_FLAG_HIDDEN);

        // -- Create second panel --
        let panel2 = lv_obj_create(parent);
        lv_obj_set_height(panel2, lv_size_content());

        let panel2_title = lv_label_create(panel2);
        lv_label_set_text(panel2_title, c"Your Profile".as_ptr());
        lv_obj_add_style(panel2_title, style_title, 0);

        let user_name_label = lv_label_create(panel2);
        lv_label_set_text(user_name_label, c"User name".as_ptr());
        lv_obj_add_style(user_name_label, style_text_muted, 0);

        let user_name = lv_textarea_create(panel2);
        lv_textarea_set_one_line(user_name, TRUE);
        lv_textarea_set_placeholder_text(user_name, c"Your name".as_ptr());
        lv_obj_add_event_cb(
            user_name,
            Some(ta_event_cb),
            EVT_ALL,
            kb as *mut core::ffi::c_void,
        );

        let password_label = lv_label_create(panel2);
        lv_label_set_text(password_label, c"Password".as_ptr());
        lv_obj_add_style(password_label, style_text_muted, 0);

        let password = lv_textarea_create(panel2);
        lv_textarea_set_one_line(password, TRUE);
        lv_textarea_set_password_mode(password, TRUE);
        lv_textarea_set_placeholder_text(password, c"Min. 8 chars.".as_ptr());
        lv_obj_add_event_cb(
            password,
            Some(ta_event_cb),
            EVT_ALL,
            kb as *mut core::ffi::c_void,
        );

        let gender_label = lv_label_create(panel2);
        lv_label_set_text(gender_label, c"Gender".as_ptr());
        lv_obj_add_style(gender_label, style_text_muted, 0);

        let gender = lv_dropdown_create(panel2);
        lv_dropdown_set_options_static(gender, to_lv_str("Male\nFemale\nOther\0"));

        let birthday_label = lv_label_create(panel2);
        lv_label_set_text(birthday_label, c"Birthday".as_ptr());
        lv_obj_add_style(birthday_label, style_text_muted, 0);

        let birthdate = lv_textarea_create(panel2);
        lv_textarea_set_one_line(birthdate, TRUE);
        lv_obj_add_event_cb(
            birthdate,
            Some(birthday_event_cb),
            EVT_ALL,
            core::ptr::null_mut(),
        );

        // --- Create third panel ---
        let panel3 = lv_obj_create(parent);
        let panel3_title = lv_label_create(panel3);
        lv_label_set_text(panel3_title, c"Your skills".as_ptr());
        lv_obj_add_style(panel3_title, style_title, 0);

        let experience_label = lv_label_create(panel3);
        lv_label_set_text(experience_label, c"Experience".as_ptr());
        lv_obj_add_style(experience_label, style_text_muted, 0);

        let slider1 = lv_slider_create(panel3);
        lv_obj_set_width(slider1, lv_pct(95));
        lv_obj_add_event_cb(
            slider1,
            Some(slider_event_cb),
            EVT_ALL,
            core::ptr::null_mut(),
        );
        lv_obj_refresh_ext_draw_size(slider1);

        let team_player_label = lv_label_create(panel3);
        lv_label_set_text(team_player_label, c"Team player".as_ptr());
        lv_obj_add_style(team_player_label, style_text_muted, 0);

        let sw1 = lv_switch_create(panel3);

        let hard_working_label = lv_label_create(panel3);
        lv_label_set_text(hard_working_label, c"Hard working".as_ptr());
        lv_obj_add_style(hard_working_label, style_text_muted, 0);

        let sw2 = lv_switch_create(panel3);

        // --- Grid Main Layout ---
        lv_obj_set_grid_dsc_array(parent, MAIN_GRID_COLS.as_ptr(), MAIN_GRID_ROWS.as_ptr());

        // --- Panel 1 ---
        lv_obj_set_grid_cell(panel1, GA_STRETCH, 0, 2, GA_CENTER, 0, 1);
        lv_obj_set_grid_dsc_array(panel1, GRID_1_COL.as_ptr(), GRID_1_ROW.as_ptr());
        lv_obj_set_grid_cell(avatar, GA_CENTER, 0, 1, GA_CENTER, 0, 5);
        lv_obj_set_grid_cell(name, GA_START, 2, 2, GA_CENTER, 0, 1);
        lv_obj_set_grid_cell(dsc, GA_STRETCH, 2, 4, GA_START, 1, 1);
        lv_obj_set_grid_cell(email_icn, GA_CENTER, 2, 1, GA_CENTER, 3, 1);
        lv_obj_set_grid_cell(email_label, GA_START, 3, 1, GA_CENTER, 3, 1);
        lv_obj_set_grid_cell(call_icn, GA_CENTER, 2, 1, GA_CENTER, 4, 1);
        lv_obj_set_grid_cell(call_label, GA_START, 3, 1, GA_CENTER, 4, 1);
        lv_obj_set_grid_cell(log_out_btn, GA_STRETCH, 4, 1, GA_CENTER, 3, 2);
        lv_obj_set_grid_cell(invite_btn, GA_STRETCH, 5, 1, GA_CENTER, 3, 2);

        // --- Panel 2 ---
        lv_obj_set_grid_cell(panel2, GA_STRETCH, 0, 1, GA_START, 1, 1);
        lv_obj_set_grid_dsc_array(panel2, GRID_2_COL.as_ptr(), GRID_2_ROW.as_ptr());
        lv_obj_set_grid_cell(panel2_title, GA_START, 0, 2, GA_START, 0, 1);
        lv_obj_set_grid_cell(user_name, GA_STRETCH, 0, 1, GA_CENTER, 3, 1);
        lv_obj_set_grid_cell(user_name_label, GA_START, 0, 1, GA_START, 2, 1);
        lv_obj_set_grid_cell(password, GA_STRETCH, 1, 1, GA_CENTER, 3, 1);
        lv_obj_set_grid_cell(password_label, GA_START, 1, 1, GA_START, 2, 1);
        lv_obj_set_grid_cell(birthdate, GA_STRETCH, 1, 1, GA_CENTER, 6, 1);
        lv_obj_set_grid_cell(birthday_label, GA_START, 1, 1, GA_START, 5, 1);
        lv_obj_set_grid_cell(gender, GA_STRETCH, 0, 1, GA_CENTER, 6, 1);
        lv_obj_set_grid_cell(gender_label, GA_START, 0, 1, GA_START, 5, 1);

        // --- Panel 3 ---
        lv_obj_set_grid_cell(panel3, GA_STRETCH, 1, 1, GA_STRETCH, 1, 1);
        lv_obj_set_grid_dsc_array(panel3, GRID_2_COL.as_ptr(), GRID_2_ROW.as_ptr());
        lv_obj_set_grid_cell(panel3_title, GA_START, 0, 2, GA_START, 0, 1);
        lv_obj_set_grid_cell(slider1, GA_CENTER, 0, 2, GA_CENTER, 3, 1);
        lv_obj_set_grid_cell(experience_label, GA_START, 0, 1, GA_START, 2, 1);
        lv_obj_set_grid_cell(sw2, GA_START, 1, 1, GA_CENTER, 6, 1);
        lv_obj_set_grid_cell(hard_working_label, GA_START, 0, 1, GA_START, 5, 1);
        lv_obj_set_grid_cell(sw1, GA_START, 0, 1, GA_CENTER, 6, 1);
        lv_obj_set_grid_cell(team_player_label, GA_START, 1, 1, GA_START, 5, 1);
    }
}

fn analytics_create(parent: *mut lv_obj_t) {
    let s = get_styles();

    unsafe {
        let style_title = &mut s.style_title;

        lv_obj_set_flex_flow(parent, FF_ROW_WRAP);

        let chart1_cont = lv_obj_create(parent);
        lv_obj_set_flex_grow(chart1_cont, 1);
        lv_obj_set_grid_dsc_array(
            chart1_cont,
            CHART_GRID_COLS.as_ptr(),
            CHART_GRID_ROWS.as_ptr(),
        );

        lv_obj_set_height(chart1_cont, lv_pct(100));
        lv_obj_set_style_max_height(chart1_cont, 300, 0);

        let title = lv_label_create(chart1_cont);
        lv_label_set_text(title, c"Unique Visitors".as_ptr());
        lv_obj_add_style(title, style_title, 0);

        lv_obj_set_grid_cell(title, GA_START, 0, 2, GA_START, 0, 1);

        let chart1 = lv_chart_create(chart1_cont);
        CHART1_PTR.store(chart1, Ordering::Relaxed);
        lv_group_add_obj(lv_group_get_default(), chart1);
        lv_obj_add_flag(chart1, LV_OBJ_FLAG_SCROLL_ON_FOCUS);
        lv_obj_set_grid_cell(chart1, GA_STRETCH, 1, 1, GA_STRETCH, 1, 1);

        lv_chart_set_axis_tick(chart1, LV_CHART_AXIS_PRIMARY_Y as u8, 0, 0, 5, 1, TRUE, 80);
        lv_chart_set_axis_tick(chart1, LV_CHART_AXIS_PRIMARY_X as u8, 0, 0, 12, 1, TRUE, 50);
        lv_chart_set_div_line_count(chart1, 0, 12);
        lv_chart_set_point_count(chart1, 12);

        lv_obj_add_event_cb(chart1, Some(chart_event_cb), EVT_ALL, core::ptr::null_mut());

        lv_obj_set_style_border_side(
            chart1,
            (LV_BORDER_SIDE_LEFT | LV_BORDER_SIDE_BOTTOM) as u8,
            0,
        );
        lv_obj_set_style_radius(chart1, 0, 0);

        let ser1_color = lv_theme_get_color_primary(chart1);
        let ser1 = lv_chart_add_series(chart1, ser1_color, LV_CHART_AXIS_PRIMARY_Y as u8);
        set_random_values(chart1, ser1, 13, 10, 80);
        SER1_PTR.store(ser1, Ordering::Relaxed);

        let chart2_cont = lv_obj_create(parent);
        lv_obj_add_flag(chart2_cont, LV_OBJ_FLAG_LAYOUT_1); // same as LV_OBJ_FLAG_FLEX_IN_NEW_TRACK
        lv_obj_set_flex_grow(chart2_cont, 1);

        lv_obj_set_height(chart2_cont, lv_pct(100));
        lv_obj_set_style_max_height(chart2_cont, 300, 0);

        lv_obj_set_grid_dsc_array(
            chart2_cont,
            CHART_GRID_COLS.as_ptr(),
            CHART_GRID_ROWS.as_ptr(),
        );
        let title = lv_label_create(chart2_cont);
        lv_label_set_text(title, c"Monthly Revenue".as_ptr());
        lv_obj_add_style(title, style_title, 0);
        lv_obj_set_grid_cell(title, GA_START, 0, 2, GA_START, 0, 1);

        let chart2 = lv_chart_create(chart2_cont);
        CHART2_PTR.store(chart2, Ordering::Relaxed);
        lv_group_add_obj(lv_group_get_default(), chart2);
        lv_obj_add_flag(chart2, LV_OBJ_FLAG_SCROLL_ON_FOCUS);
        lv_obj_set_grid_cell(chart2, GA_STRETCH, 1, 1, GA_STRETCH, 1, 1);
        lv_chart_set_axis_tick(chart2, LV_CHART_AXIS_PRIMARY_Y as u8, 0, 0, 5, 1, TRUE, 80);
        lv_chart_set_axis_tick(chart2, LV_CHART_AXIS_PRIMARY_X as u8, 0, 0, 12, 1, TRUE, 50);
        lv_obj_set_size(chart2, lv_pct(100), lv_pct(100));
        lv_chart_set_type(chart2, LV_CHART_TYPE_BAR as u8);

        lv_chart_set_div_line_count(chart2, 6, 0);
        lv_chart_set_point_count(chart2, 12);

        lv_obj_add_event_cb(chart2, Some(chart_event_cb), EVT_ALL, core::ptr::null_mut());

        lv_chart_set_zoom_x(chart2, 256 * 2);
        lv_obj_set_style_border_side(
            chart2,
            (LV_BORDER_SIDE_LEFT | LV_BORDER_SIDE_BOTTOM) as u8,
            0,
        );
        lv_obj_set_style_radius(chart2, 0, 0);
        lv_obj_set_style_pad_row(chart2, 16, 0);
        lv_obj_set_style_pad_column(chart2, 16, 0);

        let ser2_color = lv_palette_lighten(PALETTE_GREY, 1);
        let ser2 = lv_chart_add_series(chart2, ser2_color, LV_CHART_AXIS_PRIMARY_Y as u8);
        SER2_PTR.store(ser2, Ordering::Relaxed);
        set_random_values(chart2, ser2, 13, 10, 80);

        let ser3_color = lv_theme_get_color_primary(chart1);
        let ser3 = lv_chart_add_series(chart2, ser3_color, LV_CHART_AXIS_PRIMARY_Y as u8);
        SER3_PTR.store(ser3, Ordering::Relaxed);
        set_random_values(chart2, ser3, 13, 10, 80);

        // Setup meters
        let mut scale: *mut lv_meter_scale_t;
        let mut indic: *mut lv_meter_indicator_t;
        let meter1 = create_meter_box(
            parent,
            c"Monthly Target",
            c"Revenue: 63%",
            c"Sales: 44%",
            c"Costs: 58%",
        );
        METER1_PTR.store(meter1, core::sync::atomic::Ordering::Relaxed);

        lv_obj_add_flag(lv_obj_get_parent(meter1), LV_OBJ_FLAG_LAYOUT_1); // same as LV_OBJ_FLAG_FLEX_IN_NEW_TRACK
        scale = lv_meter_add_scale(meter1);
        lv_meter_set_scale_range(meter1, scale, 0, 100, 270, 90);
        lv_meter_set_scale_ticks(meter1, scale, 0, 0, 0, COLOR_BLACK);

        let mut anim = core::mem::MaybeUninit::<lv_anim_t>::zeroed().assume_init();
        lv_anim_init(&mut anim);
        anim.start_value = 20;
        anim.end_value = 100;
        anim.repeat_cnt = LV_ANIM_REPEAT_INFINITE as u16;

        let mut arc_color = lv_palette_main(PALETTE_BLUE);
        indic = lv_meter_add_arc(meter1, scale, 15, arc_color, 0);
        anim.exec_cb = Some(meter1_indic1_anim_cb);
        anim.var = indic as *mut core::ffi::c_void;
        anim.time = 4100;
        anim.playback_time = 3200;
        lv_anim_start(&anim); // start the 1st animation

        arc_color = lv_palette_main(PALETTE_RED);
        indic = lv_meter_add_arc(meter1, scale, 15, arc_color, -20);
        anim.exec_cb = Some(meter1_indic2_anim_cb);
        anim.var = indic as *mut core::ffi::c_void;
        anim.time = 2600;
        anim.playback_time = 3200;
        anim.user_data = indic as *mut core::ffi::c_void;
        lv_anim_start(&anim); // start 2nd animation

        arc_color = lv_palette_main(PALETTE_GREEN);
        indic = lv_meter_add_arc(meter1, scale, 15, arc_color, -40);
        anim.exec_cb = Some(meter1_indic3_anim_cb);
        anim.var = indic as *mut core::ffi::c_void;
        anim.time = 2800;
        anim.playback_time = 1800;
        lv_anim_start(&anim); // start 3rd animation

        let meter2 = create_meter_box(parent, c"Sessions", c"Desktop: ", c"Tablet: ", c"Mobile: ");
        METER2_PTR.store(meter2, core::sync::atomic::Ordering::Relaxed);
        scale = lv_meter_add_scale(meter2);
        lv_meter_set_scale_range(meter2, scale, 0, 100, 360, 90);
        lv_meter_set_scale_ticks(meter2, scale, 0, 0, 0, COLOR_BLACK);

        arc_color = lv_palette_main(PALETTE_RED);
        let indic0 = lv_meter_add_arc(meter2, scale, 20, arc_color, -10);
        METER2_INDIC[0].store(indic0, Ordering::Relaxed);
        lv_meter_set_indicator_start_value(meter2, indic0, 0);
        lv_meter_set_indicator_end_value(meter2, indic0, 39);

        arc_color = lv_palette_main(PALETTE_BLUE);
        let indic1 = lv_meter_add_arc(meter2, scale, 30, arc_color, 0);
        METER2_INDIC[1].store(indic1, Ordering::Relaxed);
        lv_meter_set_indicator_start_value(meter2, indic1, 40);
        lv_meter_set_indicator_end_value(meter2, indic1, 69);

        arc_color = lv_palette_main(PALETTE_GREEN);
        let indic2 = lv_meter_add_arc(meter2, scale, 10, arc_color, -20);
        METER2_INDIC[2].store(indic2, Ordering::Relaxed);
        lv_meter_set_indicator_start_value(meter2, indic2, 70);
        lv_meter_set_indicator_end_value(meter2, indic2, 99);

        let meter2_indic_addr = core::ptr::addr_of!(METER2_INDIC) as *mut core::ffi::c_void;
        let meter2_timer = lv_timer_create(Some(meter2_timer_cb), 100, meter2_indic_addr);
        METER2_TIMER.store(meter2_timer, Ordering::Relaxed);

        let meter3 = create_meter_box(
            parent,
            c"Network Speed",
            c"Low Speed",
            c"Normal Speed",
            c"High Speed",
        );
        METER3_PTR.store(meter3, Ordering::Relaxed);

        // Add a special circle to the needle' pivot
        lv_obj_set_style_pad_left(meter3, 10, 0);
        lv_obj_set_style_pad_right(meter3, 10, 0);
        lv_obj_set_style_width(meter3, 10, LV_PART_INDICATOR);
        lv_obj_set_style_height(meter3, 10, LV_PART_INDICATOR);
        lv_obj_set_style_radius(meter3, LV_RADIUS_CIRCLE as i16, LV_PART_INDICATOR);
        lv_obj_set_style_bg_opa(meter3, LV_OPA_COVER as u8, LV_PART_INDICATOR);
        let indic_color = lv_palette_darken(PALETTE_GREY, 4);
        lv_obj_set_style_bg_color(meter3, indic_color, LV_PART_INDICATOR);
        lv_obj_set_style_outline_color(meter3, COLOR_WHITE, LV_PART_INDICATOR);
        lv_obj_set_style_outline_width(meter3, 3, LV_PART_INDICATOR);
        let tick_color = lv_palette_darken(PALETTE_GREY, 1);
        lv_obj_set_style_text_color(meter3, tick_color, LV_PART_TICKS);

        scale = lv_meter_add_scale(meter3);
        lv_meter_set_scale_range(meter3, scale, 10, 60, 220, 360 - 220);
        lv_meter_set_scale_ticks(meter3, scale, 21, 3, 17, COLOR_WHITE);
        lv_meter_set_scale_major_ticks(meter3, scale, 4, 4, 22, COLOR_WHITE, 15);

        arc_color = lv_palette_main(PALETTE_RED);
        indic = lv_meter_add_arc(meter3, scale, 10, arc_color, 0);
        lv_meter_set_indicator_start_value(meter3, indic, 0);
        lv_meter_set_indicator_end_value(meter3, indic, 20);

        let mut scale_color = lv_palette_darken(PALETTE_RED, 3);
        indic = lv_meter_add_scale_lines(meter3, scale, scale_color, scale_color, TRUE, 0);
        lv_meter_set_indicator_start_value(meter3, indic, 0);
        lv_meter_set_indicator_end_value(meter3, indic, 20);

        arc_color = lv_palette_main(PALETTE_BLUE);
        indic = lv_meter_add_arc(meter3, scale, 12, arc_color, 0);
        lv_meter_set_indicator_start_value(meter3, indic, 20);
        lv_meter_set_indicator_end_value(meter3, indic, 40);

        scale_color = lv_palette_darken(PALETTE_BLUE, 3);
        indic = lv_meter_add_scale_lines(meter3, scale, scale_color, scale_color, TRUE, 0);
        lv_meter_set_indicator_start_value(meter3, indic, 20);
        lv_meter_set_indicator_end_value(meter3, indic, 40);

        arc_color = lv_palette_main(PALETTE_GREEN);
        indic = lv_meter_add_arc(meter3, scale, 10, arc_color, 0);
        lv_meter_set_indicator_start_value(meter3, indic, 40);
        lv_meter_set_indicator_end_value(meter3, indic, 60);

        scale_color = lv_palette_darken(PALETTE_GREEN, 3);
        indic = lv_meter_add_scale_lines(meter3, scale, scale_color, scale_color, TRUE, 0);
        lv_meter_set_indicator_start_value(meter3, indic, 40);
        lv_meter_set_indicator_end_value(meter3, indic, 60);

        let needle_color = lv_palette_darken(PALETTE_GREY, 4);
        indic = lv_meter_add_needle_line(meter3, scale, 4, needle_color, -25);

        let mbps_label = lv_label_create(meter3);
        lv_label_set_text(mbps_label, c"_".as_ptr());
        lv_obj_add_style(mbps_label, style_title, 0);

        let mbps_unit_label = lv_label_create(meter3);
        lv_label_set_text(mbps_unit_label, c"Mbps".as_ptr());

        lv_anim_init(&mut anim);
        anim.start_value = 10;
        anim.end_value = 60;
        anim.repeat_cnt = LV_ANIM_REPEAT_INFINITE as u16;
        anim.var = indic as *mut core::ffi::c_void;
        anim.time = 4100;
        anim.playback_time = 800;
        anim.exec_cb = Some(meter3_anim_cb);
        lv_anim_start(&anim);

        lv_obj_update_layout(parent);

        let meter_w = lv_obj_get_width(meter1);
        lv_obj_set_height(meter1, meter_w);
        lv_obj_set_height(meter2, meter_w);
        lv_obj_set_height(meter3, meter_w);

        lv_obj_align(mbps_label, LV_ALIGN_TOP_MID as u8, 10, lv_pct(55));
        lv_obj_align_to(
            mbps_unit_label,
            mbps_label,
            LV_ALIGN_OUT_RIGHT_BOTTOM as u8,
            10,
            0,
        );
    }
}

fn shop_create(parent: *mut lv_obj_t) {
    let s = get_styles();

    unsafe {
        let style_title = &mut s.style_title;
        let style_text_muted = &mut s.style_text_muted;

        lv_obj_set_flex_flow(parent, FF_ROW_WRAP);

        println!("create panel1");
        let panel1 = lv_obj_create(parent);
        lv_obj_set_size(panel1, lv_pct(100), lv_size_content());
        lv_obj_set_style_pad_bottom(panel1, 30, 0);

        let title = lv_label_create(panel1);
        lv_label_set_text(title, c"Monthly Summary".as_ptr());
        lv_obj_add_style(title, style_title, 0);

        let date = lv_label_create(panel1);
        lv_label_set_text(date, c"8-15 July, 2021".as_ptr());
        lv_obj_add_style(date, style_text_muted, 0);

        let amount = lv_label_create(panel1);
        lv_label_set_text(amount, c"$27,123.25".as_ptr());
        lv_obj_add_style(amount, style_title, 0);

        let hint = lv_label_create(panel1);
        let mut s: String<64> = String::new();
        let up_symbol = core::str::from_utf8_unchecked(LV_SYMBOL_UP);
        if write!(s, "{} 17% growth this week\0", up_symbol).is_ok() {
            lv_label_set_text(hint, s.as_ptr());
        }
        let hint_color = lv_palette_main(PALETTE_GREEN);
        lv_obj_set_style_text_color(hint, hint_color, 0);

        let chart3 = lv_chart_create(panel1);
        CHART3_PTR.store(chart3, Ordering::Relaxed);
        lv_chart_set_axis_tick(chart3, LV_CHART_AXIS_PRIMARY_Y as u8, 0, 0, 6, 1, TRUE, 80);
        lv_chart_set_axis_tick(chart3, LV_CHART_AXIS_PRIMARY_X as u8, 0, 0, 7, 1, TRUE, 50);
        lv_chart_set_type(chart3, LV_CHART_TYPE_BAR as u8);
        lv_chart_set_div_line_count(chart3, 6, 0);
        lv_chart_set_point_count(chart3, 7);
        lv_obj_add_event_cb(
            chart3,
            Some(shop_chart_event_cb),
            EVT_ALL,
            core::ptr::null_mut(),
        );

        let ser4_color = lv_theme_get_color_primary(chart3);
        let ser4 = lv_chart_add_series(chart3, ser4_color, LV_CHART_AXIS_PRIMARY_Y as u8);
        SER4_PTR.store(ser4, Ordering::Relaxed);
        set_random_values(chart3, ser4, 12, 60, 90);

        lv_obj_set_size(chart3, lv_pct(100), lv_pct(100));
        lv_obj_set_style_pad_column(chart3, lv_dpx(30) as i16, 0);

        lv_obj_set_grid_dsc_array(panel1, SHOP_GRID_COLS.as_ptr(), SHOP_GRID_ROWS.as_ptr());
        lv_obj_set_grid_cell(title, GA_START, 0, 1, GA_START, 0, 1);
        lv_obj_set_grid_cell(date, GA_START, 0, 1, GA_START, 1, 1);
        lv_obj_set_grid_cell(amount, GA_START, 0, 1, GA_START, 3, 1);
        lv_obj_set_grid_cell(hint, GA_START, 0, 1, GA_START, 4, 1);
        lv_obj_set_grid_cell(chart3, GA_STRETCH, 1, 1, GA_STRETCH, 0, 5);

        let list = lv_obj_create(parent);
        lv_obj_set_height(list, lv_pct(100));
        lv_obj_set_style_max_height(list, 300, 0);

        lv_obj_set_flex_flow(list, FF_COLUMN);
        lv_obj_set_flex_grow(list, 1);
        lv_obj_add_flag(list, LV_OBJ_FLAG_LAYOUT_1); // same as LV_OBJ_FLAG_FLEX_IN_NEW_TRACK

        let title = lv_label_create(list);
        lv_label_set_text(title, c"Top products".as_ptr());
        lv_obj_add_style(title, style_title, 0);

        println!("adding image src");
        let img_src = core::ptr::addr_of!(img_clothes) as *const _;
        create_shop_item(list, img_src, c"Blue jeans", c"Clothes", c"$722");
        create_shop_item(list, img_src, c"Blue jeans", c"Clothes", c"$411");
        create_shop_item(list, img_src, c"Blue jeans", c"Clothes", c"$917");
        create_shop_item(list, img_src, c"Blue jeans", c"Clothes", c"$64");
        create_shop_item(list, img_src, c"Blue jeans", c"Clothes", c"$805");

        let notifications = lv_obj_create(parent);
        lv_obj_set_height(notifications, lv_pct(100));
        lv_obj_set_style_max_height(notifications, 300, 0);

        lv_obj_set_flex_flow(notifications, FF_COLUMN);
        lv_obj_set_flex_grow(notifications, 1);

        let title = lv_label_create(notifications);
        lv_label_set_text(title, c"Notification".as_ptr());
        lv_obj_add_style(title, style_title, 0);

        println!("adding check boxes");

        let mut cb = lv_checkbox_create(notifications);
        lv_checkbox_set_text(cb, c"Item purchased".as_ptr());

        cb = lv_checkbox_create(notifications);
        lv_checkbox_set_text(cb, c"New connection".as_ptr());

        cb = lv_checkbox_create(notifications);
        lv_checkbox_set_text(cb, c"New subscriber".as_ptr());
        lv_obj_add_state(cb, LV_STATE_CHECKED as u16);

        cb = lv_checkbox_create(notifications);
        lv_checkbox_set_text(cb, c"New message".as_ptr());
        lv_obj_add_state(cb, LV_STATE_DISABLED as u16);

        cb = lv_checkbox_create(notifications);
        lv_checkbox_set_text(cb, c"Milestone reached".as_ptr());
        lv_obj_add_state(cb, (LV_STATE_CHECKED | LV_STATE_DISABLED) as u16);

        cb = lv_checkbox_create(notifications);
        lv_checkbox_set_text(cb, c"Out of stock".as_ptr());
    }
}

fn color_changer_create(parent: *mut lv_obj_t) {
    unsafe {
        let color_cont = lv_obj_create(parent);
        lv_obj_remove_style(
            color_cont,
            core::ptr::null_mut(),
            LV_PART_ANY | LV_STATE_ANY,
        ); // is lv_obj_remove_style_all(cont)
        lv_obj_set_flex_flow(color_cont, FF_ROW);
        lv_obj_set_flex_align(color_cont, FA_SPACE_EVENLY, FA_CENTER, FA_CENTER);
        lv_obj_add_flag(color_cont, LV_OBJ_FLAG_FLOATING);

        lv_obj_set_style_bg_color(color_cont, COLOR_WHITE, 0);
        lv_obj_set_style_pad_right(color_cont, lv_dpx(55) as i16, 0);
        lv_obj_set_style_bg_opa(color_cont, LV_OPA_COVER as u8, 0);
        lv_obj_set_style_radius(color_cont, LV_RADIUS_CIRCLE as i16, 0);
        lv_obj_set_size(color_cont, lv_dpx(60) as i16, lv_dpx(60) as i16);
        lv_obj_align(
            color_cont,
            LV_ALIGN_BOTTOM_RIGHT as u8,
            -lv_dpx(10) as i16,
            -lv_dpx(10) as i16,
        );

        for p in PALETTE.iter() {
            // Smaller color dots - used to select color theme for page
            let c = lv_btn_create(color_cont);
            let color = lv_palette_main(*p as lv_palette_t);
            lv_obj_set_style_bg_color(c, color, 0);
            lv_obj_set_style_radius(c, LV_RADIUS_CIRCLE as i16, 0);
            lv_obj_set_style_opa(c, LV_OPA_TRANSP as u8, 0);
            lv_obj_set_size(c, 30, 30); // was 20, 20
            lv_obj_add_event_cb(
                c,
                Some(color_event_cb),
                EVT_ALL,
                p as *const _ as *mut core::ffi::c_void,
            );
            lv_obj_clear_flag(c, LV_OBJ_FLAG_SCROLL_ON_FOCUS);
        }

        // setup for large color dot with water drop inside, bottom right on screen
        let btn = lv_btn_create(parent);
        lv_obj_add_flag(btn, LV_OBJ_FLAG_FLOATING | LV_OBJ_FLAG_CLICKABLE);
        lv_obj_set_style_bg_color(btn, COLOR_WHITE, LV_STATE_CHECKED);
        lv_obj_set_style_pad_all(btn, 10, 0);

        lv_obj_set_style_radius(btn, LV_RADIUS_CIRCLE as i16, 0);
        lv_obj_add_event_cb(
            btn,
            Some(color_changer_event_cb),
            EVT_ALL,
            color_cont as *mut core::ffi::c_void,
        );
        lv_obj_set_style_shadow_width(btn, 0, 0);
        lv_obj_set_style_bg_img_src(btn, LV_SYMBOL_TINT.as_ptr() as *const _, 0);
        lv_obj_set_size(btn, lv_dpx(50) as i16, lv_dpx(50) as i16);
        lv_obj_align(
            btn,
            LV_ALIGN_BOTTOM_RIGHT as u8,
            -lv_dpx(15) as i16,
            -lv_dpx(15) as i16,
        );
    }
}

#[esp_hal::ram]
extern "C" fn color_changer_anim_cb(var: *mut core::ffi::c_void, mut v: i32) {
    let obj = var as *mut lv_obj_t;
    unsafe {
        let max_w = lv_obj_get_width(lv_obj_get_parent(obj)) - lv_dpx(20) as i16;
        let w = lv_map(v, 0, 256, lv_dpx(60), max_w as i32) as i16;
        lv_obj_set_width(obj, w);
        lv_obj_align(
            obj,
            LV_ALIGN_BOTTOM_RIGHT as u8,
            -lv_dpx(10) as i16,
            -lv_dpx(10) as i16,
        );

        if v > LV_OPA_COVER as i32 {
            v = LV_OPA_COVER as i32;
        }

        for i in 0..lv_obj_get_child_cnt(obj) {
            lv_obj_set_style_opa(lv_obj_get_child(obj, i as i32), v as u8, 0);
        }
    }
}

#[esp_hal::ram]
extern "C" fn color_changer_event_cb(e: *mut lv_event_t) {
    unsafe {
        if lv_event_get_code(e) == EVT_CLICKED {
            let color_cont = lv_event_get_user_data(e) as *mut lv_obj_t;

            // Setup animation
            let mut anim = core::mem::MaybeUninit::<lv_anim_t>::zeroed().assume_init();
            lv_anim_init(&mut anim);
            anim.var = color_cont as *mut core::ffi::c_void;
            anim.time = 200;
            anim.exec_cb = Some(color_changer_anim_cb);

            if lv_obj_get_width(color_cont) < (LV_HOR_RES / 2) as i16 {
                anim.start_value = 0;
                anim.end_value = 256;
            } else {
                anim.start_value = 256;
                anim.end_value = 0;
            }
            lv_anim_start(&anim);
        }
    }
}

// Color selection (color dot) callback
#[esp_hal::ram]
extern "C" fn color_event_cb(e: *mut lv_event_t) {
    let s = get_styles();

    unsafe {
        let style_icon = &mut s.style_icon;

        let code = lv_event_get_code(e);
        let obj = lv_event_get_target(e);

        if code == EVT_FOCUSED {
            let color_cont = lv_obj_get_parent(obj);
            if lv_obj_get_width(color_cont) < (LV_HOR_RES / 2) as i16 {
                let mut anim = core::mem::MaybeUninit::<lv_anim_t>::zeroed().assume_init();
                lv_anim_init(&mut anim);
                anim.var = color_cont as *mut core::ffi::c_void;
                anim.time = 200;
                anim.start_value = 0;
                anim.end_value = 256;
                anim.exec_cb = Some(color_changer_anim_cb);
                lv_anim_start(&anim);
            }
        } else if code == EVT_CLICKED {
            let palette_primary_ptr = lv_event_get_user_data(e) as *mut lv_palette_t;
            let palette_primary = *palette_primary_ptr;

            // Didn't use this just keep secondary palette grey
            //let mut palette_secondary = palette_primary + 3; // use another palette as secondary
            //if palette_secondary > PALETTE_LAST {
            //    palette_secondary = PALETTE_RED;
            //}

            lv_theme_default_init(
                core::ptr::null_mut(),
                lv_palette_main(palette_primary),
                lv_palette_main(PALETTE_GREY),
                LV_THEME_DEFAULT_DARK as i32,
                FONT_NORMAL.load(Ordering::Relaxed),
            );

            let color = lv_palette_main(palette_primary);
            lv_style_set_text_color(style_icon, color);

            let chart1_ptr = CHART1_PTR.load(Ordering::Relaxed);
            let ser1_ptr = SER1_PTR.load(Ordering::Relaxed);
            lv_chart_set_series_color(chart1_ptr, ser1_ptr, color);

            let chart2_ptr = CHART2_PTR.load(Ordering::Relaxed);
            let ser3_ptr = SER3_PTR.load(Ordering::Relaxed);
            lv_chart_set_series_color(chart2_ptr, ser3_ptr, color);
        }
    }
}

fn create_meter_box(
    parent: *mut lv_obj_t,
    title: &CStr,
    text1: &CStr,
    text2: &CStr,
    text3: &CStr,
) -> *mut lv_obj_t {
    let s = get_styles();

    unsafe {
        let style_title = &mut s.style_title;
        let style_bullet = &mut s.style_bullet;

        let cont = lv_obj_create(parent);
        lv_obj_set_height(cont, lv_size_content());
        lv_obj_set_flex_grow(cont, 1);

        let title_label = lv_label_create(cont);
        lv_label_set_text(title_label, title.as_ptr());
        lv_obj_add_style(title_label, style_title, 0);

        let meter = lv_meter_create(cont);
        lv_obj_remove_style(meter, core::ptr::null_mut(), LV_PART_MAIN);
        lv_obj_remove_style(meter, core::ptr::null_mut(), LV_PART_INDICATOR);
        lv_obj_set_width(meter, lv_pct(100));

        let bullet1 = lv_obj_create(cont);
        lv_obj_set_size(bullet1, 13, 13);
        lv_obj_remove_style(bullet1, core::ptr::null_mut(), LV_PART_SCROLLBAR);
        lv_obj_add_style(bullet1, style_bullet, 0);
        lv_obj_set_style_bg_color(bullet1, lv_palette_main(PALETTE_RED), 0);
        let label1 = lv_label_create(cont);
        lv_label_set_text(label1, text1.as_ptr());

        let bullet2 = lv_obj_create(cont);
        lv_obj_set_size(bullet2, 13, 13);
        lv_obj_remove_style(bullet2, core::ptr::null_mut(), LV_PART_SCROLLBAR);
        lv_obj_add_style(bullet2, style_bullet, 0);
        lv_obj_set_style_bg_color(bullet2, lv_palette_main(PALETTE_BLUE), 0);
        let label2 = lv_label_create(cont);
        lv_label_set_text(label2, text2.as_ptr());

        let bullet3 = lv_obj_create(cont);
        lv_obj_set_size(bullet3, 13, 13);
        lv_obj_remove_style(bullet3, core::ptr::null_mut(), LV_PART_SCROLLBAR);
        lv_obj_add_style(bullet3, style_bullet, 0);
        lv_obj_set_style_bg_color(bullet3, lv_palette_main(PALETTE_GREEN), 0);
        let label3 = lv_label_create(cont);
        lv_label_set_text(label3, text3.as_ptr());

        lv_obj_set_grid_dsc_array(
            cont,
            METER_BOX_GRID_COLS.as_ptr(),
            METER_BOX_GRID_ROWS.as_ptr(),
        );

        // Title: Start of Col 0, spans 2 columns wide; Start of Row 0, spans 1 row high.
        lv_obj_set_grid_cell(title_label, GA_START, 0, 2, GA_START, 0, 1);

        // Meter: Start of Col 0, spans 2 columns wide; Start of Row 1, spans 1 row high.
        lv_obj_set_grid_cell(meter, GA_START, 0, 2, GA_START, 1, 1);

        // Bullet 1: Start of Col 0, spans 1 column; Start of Row 2, spans 1 row.
        lv_obj_set_grid_cell(bullet1, GA_START, 0, 1, GA_START, 2, 1);

        // Bullet 2: Start of Col 0, spans 1 column; Start of Row 3, spans 1 row.
        lv_obj_set_grid_cell(bullet2, GA_START, 0, 1, GA_START, 3, 1);

        // Bullet 3: Start of Col 0, spans 1 column; Start of Row 4, spans 1 row.
        lv_obj_set_grid_cell(bullet3, GA_START, 0, 1, GA_START, 4, 1);

        // Label 1: Stretches to fill Col 1, spans 1 column; Start of Row 2, spans 1 row.
        lv_obj_set_grid_cell(label1, GA_STRETCH, 1, 1, GA_START, 2, 1);

        // Label 2: Stretches to fill Col 1, spans 1 column; Start of Row 3, spans 1 row.
        lv_obj_set_grid_cell(label2, GA_STRETCH, 1, 1, GA_START, 3, 1);

        // Label 3: Stretches to fill Col 1, spans 1 column; Start of Row 4, spans 1 row.
        lv_obj_set_grid_cell(label3, GA_STRETCH, 1, 1, GA_START, 4, 1);

        meter
    }
}

fn create_shop_item(
    parent: *mut lv_obj_t,
    img_src: *const core::ffi::c_void,
    name: &CStr,
    category: &CStr,
    price: &CStr,
) {
    let s = get_styles();

    unsafe {
        let style_text_muted = &mut s.style_text_muted;

        let cont = lv_obj_create(parent);
        lv_obj_remove_style(cont, core::ptr::null_mut(), LV_PART_ANY | LV_STATE_ANY); // is lv_obj_remove_style_all(cont)
        lv_obj_set_size(cont, lv_pct(100), lv_size_content());
        lv_obj_set_grid_dsc_array(
            cont,
            SHOP_ITEM_GRID_COLS.as_ptr(),
            SHOP_ITEM_GRID_ROWS.as_ptr(),
        );

        let img = lv_img_create(cont);
        lv_img_set_src(img, img_src);
        lv_obj_set_grid_cell(img, GA_START, 0, 1, GA_START, 0, 2);

        let mut label = lv_label_create(cont);
        lv_label_set_text(label, name.as_ptr());
        lv_obj_set_grid_cell(label, GA_START, 2, 1, GA_END, 0, 1);

        label = lv_label_create(cont);
        lv_label_set_text(label, category.as_ptr());
        lv_obj_add_style(label, style_text_muted, 0);
        lv_obj_set_grid_cell(label, GA_START, 2, 1, GA_START, 1, 1);

        label = lv_label_create(cont);
        lv_label_set_text(label, price.as_ptr());
        lv_obj_set_grid_cell(label, GA_END, 3, 1, GA_END, 0, 1);
    }
}

#[esp_hal::ram]
extern "C" fn ta_event_cb(e: *mut lv_event_t) {
    unsafe {
        let code = lv_event_get_code(e);
        let ta = lv_event_get_target(e);
        let kb = lv_event_get_user_data(e) as *mut lv_obj_t;
        let tv = TAB_VIEW_PTR.load(Ordering::Relaxed);

        // Case 1: Text Area is focused
        if code == EVT_FOCUSED {
            if lv_indev_get_type(lv_indev_get_act()) != TYPE_KEYPAD {
                lv_keyboard_set_textarea(kb, ta);
                lv_obj_set_style_max_height(kb, (LV_VER_RES / 3) as i16, 0);
                lv_obj_update_layout(tv);

                let kb_height = lv_obj_get_height(kb);
                lv_obj_set_height(tv, LV_VER_RES as i16 - kb_height);
                lv_obj_clear_flag(kb, LV_OBJ_FLAG_HIDDEN);
                lv_obj_scroll_to_view_recursive(ta, ANIM_OFF);
            }
        }
        // Case 2: Text Area is defocused
        else if code == EVT_DEFOCUSED {
            lv_keyboard_set_textarea(kb, core::ptr::null_mut());
            lv_obj_set_height(tv, LV_VER_RES as i16);
            lv_obj_add_flag(kb, LV_OBJ_FLAG_HIDDEN);
            lv_indev_reset(core::ptr::null_mut(), ta);
        }
        // Case 3: Keyboard "Check" or "Close" pressed
        else if code == EVT_READY || code == EVT_CANCEL {
            lv_obj_set_height(tv, LV_VER_RES as i16);
            lv_obj_add_flag(kb, LV_OBJ_FLAG_HIDDEN);
            lv_obj_clear_state(ta, LV_STATE_FOCUSED as u16);
            lv_indev_reset(core::ptr::null_mut(), ta);
        }
    }
}

#[esp_hal::ram]
extern "C" fn birthday_event_cb(e: *mut lv_event_t) {
    unsafe {
        let code = lv_event_get_code(e);
        let ta = lv_event_get_target(e);

        if code == EVT_FOCUSED && lv_indev_get_type(lv_indev_get_act()) == TYPE_POINTER {
            let calendar = CALENDAR_PTR.load(Ordering::Relaxed);
            if calendar.is_null() {
                let lv_top_layer = lv_disp_get_layer_top(lv_disp_get_default());
                let bg_color = lv_palette_main(PALETTE_GREY);

                lv_obj_add_flag(lv_top_layer, LV_OBJ_FLAG_CLICKABLE);
                lv_obj_set_style_bg_opa(lv_top_layer, LV_OPA_50 as u8, 0);
                lv_obj_set_style_bg_color(lv_top_layer, bg_color, 0);

                let calendar = lv_calendar_create(lv_top_layer);
                CALENDAR_PTR.store(calendar, Ordering::Relaxed);

                lv_obj_set_size(calendar, 300, 300);
                lv_calendar_set_showed_date(calendar, 2000, 1);
                lv_obj_align(calendar, LV_ALIGN_CENTER as u8, 0, 30);
                lv_obj_add_event_cb(
                    calendar,
                    Some(calendar_event_cb),
                    EVT_VALUE_CHANGED,
                    ta as *mut core::ffi::c_void,
                );
                lv_calendar_header_dropdown_create(calendar);
            }
        }
    }
}

#[esp_hal::ram]
extern "C" fn calendar_event_cb(e: *mut lv_event_t) {
    unsafe {
        let code = lv_event_get_code(e);
        let ta = lv_event_get_user_data(e) as *mut lv_obj_t;
        let obj = lv_event_get_current_target(e);
        let lv_top_layer = lv_disp_get_layer_top(lv_disp_get_default());

        if code == EVT_VALUE_CHANGED {
            let mut date = lv_calendar_date_t {
                year: 0,
                month: 0,
                day: 0,
            };

            let res = lv_calendar_get_pressed_date(obj, &mut date);

            if res != 0 {
                let mut s: String<32> = String::new();
                if write!(s, "{:02}.{:02}.{}\0", date.day, date.month, date.year).is_ok() {
                    lv_textarea_set_text(ta, s.as_ptr() as *const _);
                }
            }

            lv_obj_del(obj);

            CALENDAR_PTR.store(core::ptr::null_mut(), core::sync::atomic::Ordering::Relaxed);

            lv_obj_clear_flag(lv_top_layer, LV_OBJ_FLAG_CLICKABLE);
            lv_obj_set_style_bg_opa(lv_top_layer, LV_OPA_TRANSP as u8, 0);
        }
    }
}

#[esp_hal::ram]
extern "C" fn slider_event_cb(e: *mut lv_event_t) {
    unsafe {
        let code = lv_event_get_code(e);
        let obj = lv_event_get_current_target(e);

        // Event 1: Expand the drawing area (for custom drawing)
        if code == EVT_REFR_EXT_DRAW_SIZE {
            let s_ptr = lv_event_get_param(e) as *mut lv_coord_t;
            if !s_ptr.is_null() {
                // Dereference and update
                *s_ptr = core::cmp::max(*s_ptr, 60);
            }
        }

        // Event 2: Draw the "Tooltip" label above the slider knob
        if code == EVT_DRAW_PART_END {
            let dsc_ptr = lv_event_get_param(e) as *mut lv_obj_draw_part_dsc_t;
            let dsc = &mut *dsc_ptr;

            // Check if we are drawing the Knob while it's pressed
            if dsc.part == LV_PART_KNOB && (*obj).state & LV_STATE_PRESSED as u16 != 0 {
                let value = lv_bar_get_value(obj);
                let font_normal = FONT_NORMAL.load(Ordering::Relaxed);

                // Format the value into a heapless string (e.g., "75%")
                let mut s: String<12> = String::new();
                if write!(s, "{}\0", value).is_err() {
                    return;
                }

                let mut text_size: lv_point_t = core::mem::zeroed();
                lv_txt_get_size(
                    &mut text_size,
                    s.as_ptr() as *const _,
                    font_normal,
                    0,
                    0,
                    LV_COORD_MAX as i16,
                    LV_TEXT_FLAG_NONE as u8,
                );

                // Pre-calculate dimensions and centers
                let draw_area = &*dsc.draw_area;
                let knob_width = lv_area_get_width(draw_area);
                let knob_center_x = draw_area.x1 + (knob_width / 2);
                let padding = lv_dpx(8) as i16;

                // 2. Define Text Area (The inner box with the number)
                let x1_text = knob_center_x - (text_size.x / 2) as i16;
                let x2_text = x1_text + text_size.x as i16;
                let y2_text = draw_area.y1 - 10;
                let y1_text = y2_text - text_size.y as i16;

                let txt_area = lv_area_t {
                    x1: x1_text,
                    x2: x2_text,
                    y1: y1_text,
                    y2: y2_text,
                };

                // 3. Define Background Area (The box with padding)
                // We use the text area bounds and just expand them by the padding
                let bg_area = lv_area_t {
                    x1: x1_text - padding,
                    x2: x2_text + padding,
                    y1: y1_text - padding,
                    y2: y2_text + padding,
                };

                // Draw Background Rectangle
                let mut rect_dsc: lv_draw_rect_dsc_t = core::mem::zeroed();
                lv_draw_rect_dsc_init(&mut rect_dsc);
                rect_dsc.bg_color = lv_palette_darken(PALETTE_GREY, 3);
                rect_dsc.radius = lv_dpx(5) as i16;
                lv_draw_rect(dsc.draw_ctx, &rect_dsc, &bg_area);

                // Draw Text Label
                let mut label_dsc: lv_draw_label_dsc_t = core::mem::zeroed();
                lv_draw_label_dsc_init(&mut label_dsc);
                label_dsc.color = COLOR_WHITE;
                label_dsc.font = font_normal;
                lv_draw_label(
                    dsc.draw_ctx,
                    &label_dsc,
                    &txt_area,
                    s.as_ptr() as *const _,
                    core::ptr::null_mut(),
                );
            }
        }
    }
}

#[esp_hal::ram]
extern "C" fn chart_event_cb(e: *mut lv_event_t) {
    unsafe {
        let code = lv_event_get_code(e);
        let obj = lv_event_get_current_target(e);

        if code == EVT_PRESSED || code == EVT_RELEASED {
            // Make the value boxes visible
            lv_obj_invalidate(obj);
        } else if code == EVT_DRAW_PART_BEGIN {
            let dsc_ptr = lv_event_get_param(e) as *mut lv_obj_draw_part_dsc_t;
            let dsc = &mut *dsc_ptr;

            // --- 1. Handle X-Axis Ticks (Month Names) ---
            if dsc.part == LV_PART_TICKS && dsc.id == LV_CHART_AXIS_PRIMARY_X {
                let month_idx = dsc.value as usize;
                if month_idx < 12 {
                    if lv_chart_get_type(obj) == LV_CHART_TYPE_BAR as u8 {
                        lv_snprintf(
                            dsc.text,
                            dsc.text_length as usize,
                            c"%s".as_ptr(),
                            MONTHS_ROMAN[month_idx].as_ptr(),
                        );
                    } else {
                        lv_snprintf(
                            dsc.text,
                            dsc.text_length as usize,
                            c"%s".as_ptr(),
                            MONTHS_ABBR[month_idx].as_ptr(),
                        );
                    };
                }
            }
            // --- 2. Handle Item Drawing (The Faded Mask Logic) ---
            if dsc.part == LV_PART_ITEMS {
                // Ensure points p1 and p2 exist (for line charts)
                if !dsc.p1.is_null() && !dsc.p2.is_null() {
                    let p1 = &*dsc.p1;
                    let p2 = &*dsc.p2;
                    let obj_coords = &(*obj).coords;

                    // 1. Line Mask
                    let mut line_mask_param =
                        core::mem::MaybeUninit::<lv_draw_mask_line_param_t>::uninit();

                    lv_draw_mask_line_points_init(
                        line_mask_param.as_mut_ptr(),
                        p1.x,
                        p1.y,
                        p2.x,
                        p2.y,
                        LV_DRAW_MASK_LINE_SIDE_BOTTOM as u8,
                    );

                    let line_mask_id =
                        lv_draw_mask_add(line_mask_param.as_ptr() as *mut _, core::ptr::null_mut());

                    // 2. Fade Mask (gradient)
                    let h = lv_obj_get_height(obj);
                    let mut fade_mask_param =
                        core::mem::MaybeUninit::<lv_draw_mask_fade_param_t>::uninit();
                    lv_draw_mask_fade_init(
                        fade_mask_param.as_mut_ptr(),
                        obj_coords,
                        140_u8, // If i used LV_OPA_COVER fade color for teal,green,blue and blue-grey had problems
                        obj_coords.y1 + h / 8,
                        LV_OPA_TRANSP as u8,
                        obj_coords.y2,
                    );
                    let fade_mask_id =
                        lv_draw_mask_add(fade_mask_param.as_ptr() as *mut _, core::ptr::null_mut());

                    // 3. Setup Rectangle Descriptor
                    let mut rect_dsc = core::mem::MaybeUninit::<lv_draw_rect_dsc_t>::uninit();
                    lv_draw_rect_dsc_init(rect_dsc.as_mut_ptr());
                    let rect_dsc = &mut *rect_dsc.as_mut_ptr();
                    rect_dsc.bg_opa = LV_OPA_50 as u8;
                    rect_dsc.bg_color = (*dsc.line_dsc).color;

                    // 3. Clipping Logic
                    let mut obj_clip_area = lv_area_t {
                        x1: 0,
                        y1: 0,
                        x2: 0,
                        y2: 0,
                    };
                    // Calculate intersection of draw_ctx clip area and object coordinates
                    let ctx = &mut *dsc.draw_ctx;
                    _lv_area_intersect(&mut obj_clip_area, ctx.clip_area, obj_coords);

                    // Swap the clip area
                    let clip_area_ori = ctx.clip_area;
                    ctx.clip_area = &obj_clip_area;

                    // 4. Calculate Area and Draw
                    let a = lv_area_t {
                        x1: p1.x,
                        x2: p2.x - 1,
                        y1: core::cmp::min(p1.y, p2.y),
                        y2: obj_coords.y2,
                    };

                    lv_draw_rect(dsc.draw_ctx, rect_dsc, &a);

                    // Restore original clip area
                    ctx.clip_area = clip_area_ori;

                    // 5. Cleanup (Crucial!)
                    lv_draw_mask_remove_id(line_mask_id);
                    lv_draw_mask_remove_id(fade_mask_id);
                }

                // Setup chart series pointer
                let ser = dsc.sub_part_ptr as *const lv_chart_series_t;

                // Check if this specific point is the one being pressed
                if lv_chart_get_pressed_point(obj) == dsc.id {
                    let chart_type = lv_chart_get_type(obj);

                    // 1. Highlight the point/bar
                    if chart_type == LV_CHART_TYPE_LINE as u8 {
                        (*dsc.rect_dsc).outline_color = COLOR_WHITE;
                        (*dsc.rect_dsc).outline_width = 2;
                    } else {
                        (*dsc.rect_dsc).shadow_color = (*ser).color;
                        (*dsc.rect_dsc).shadow_width = 15;
                        (*dsc.rect_dsc).shadow_spread = 0;
                    }

                    // 2. Prepare the value string (Fixed the snprintf format)
                    let mut buf = [0u8; 8];
                    lv_snprintf(
                        buf.as_mut_ptr() as *mut _,
                        buf.len(),
                        c"%d".as_ptr(),
                        dsc.value,
                    );

                    // 3. Calculate text size
                    let font_normal = FONT_NORMAL.load(Ordering::Relaxed);
                    let mut text_size = lv_point_t { x: 0, y: 0 };
                    lv_txt_get_size(
                        &mut text_size,
                        buf.as_ptr() as *const _,
                        font_normal,
                        0,
                        0,
                        LV_COORD_MAX as i16,
                        LV_TEXT_FLAG_NONE as u8,
                    );

                    // 4. Calculate txt_area using lvgl C's logic
                    let mut txt_area = lv_area_t {
                        x1: 0,
                        y1: 0,
                        x2: 0,
                        y2: 0,
                    };
                    let draw_area = &*dsc.draw_area;
                    let area_w = lv_area_get_width(draw_area);

                    if chart_type == LV_CHART_TYPE_BAR as u8 {
                        txt_area.y2 = draw_area.y1 - lv_dpx(15) as i16;
                        txt_area.y1 = txt_area.y2 - text_size.y;

                        // Check if this is the first series
                        if ser == lv_chart_get_series_next(obj, core::ptr::null_mut()) {
                            txt_area.x1 = draw_area.x1 + (area_w / 2);
                            txt_area.x2 = txt_area.x1 + text_size.x;
                        } else {
                            txt_area.x2 = draw_area.x1 + (area_w / 2);
                            txt_area.x1 = txt_area.x2 - text_size.x;
                        }
                    } else {
                        // Line chart centering logic
                        txt_area.x1 = draw_area.x1 + (area_w / 2) - (text_size.x / 2);
                        txt_area.x2 = txt_area.x1 + text_size.x;
                        txt_area.y2 = draw_area.y1 - lv_dpx(15) as i16;
                        txt_area.y1 = txt_area.y2 - text_size.y;
                    }

                    // 5. Draw Background Box
                    let mut bg_area = txt_area;
                    lv_area_increase(&mut bg_area, lv_dpx(8) as i16, lv_dpx(8) as i16);

                    let mut rect_draw_dsc = core::mem::MaybeUninit::<lv_draw_rect_dsc_t>::uninit();
                    lv_draw_rect_dsc_init(rect_draw_dsc.as_mut_ptr());
                    let rect_draw_dsc_ptr = rect_draw_dsc.as_mut_ptr();
                    (*rect_draw_dsc_ptr).bg_color = (*ser).color;
                    (*rect_draw_dsc_ptr).radius = lv_dpx(5) as i16;

                    lv_draw_rect(dsc.draw_ctx, rect_draw_dsc_ptr, &bg_area);

                    // 6. Draw the Label
                    let mut label_draw_dsc =
                        core::mem::MaybeUninit::<lv_draw_label_dsc_t>::uninit();
                    lv_draw_label_dsc_init(label_draw_dsc.as_mut_ptr());
                    let label_draw_dsc_ptr = label_draw_dsc.as_mut_ptr();
                    (*label_draw_dsc_ptr).color = COLOR_WHITE;
                    (*label_draw_dsc_ptr).font = font_normal;

                    lv_draw_label(
                        dsc.draw_ctx,
                        label_draw_dsc_ptr,
                        &txt_area,
                        buf.as_ptr() as *const _,
                        core::ptr::null_mut(),
                    );
                } else {
                    (*dsc.rect_dsc).outline_width = 0;
                    (*dsc.rect_dsc).shadow_width = 0;
                }
            }
        }
    }
}

#[esp_hal::ram]
extern "C" fn shop_chart_event_cb(e: *mut lv_event_t) {
    unsafe {
        let code = lv_event_get_code(e);
        let dsc_ptr = lv_event_get_param(e) as *mut lv_obj_draw_part_dsc_t;
        if dsc_ptr.is_null() {
            return;
        }

        let dsc = &mut *dsc_ptr;

        if code == EVT_DRAW_PART_BEGIN && dsc.part == LV_PART_ITEMS {
            // X-Axis Ticks
            if dsc.part == LV_PART_TICKS && dsc.id == LV_CHART_AXIS_PRIMARY_X {
                let month_idx = dsc.value as usize;

                if month_idx < MONTHS_ABBR.len() {
                    lv_snprintf(
                        dsc.text,
                        dsc.text_length as usize,
                        c"%s".as_ptr(),
                        MONTHS_ABBR[month_idx].as_ptr(),
                    );
                }
            }
            // Bar/Line items (Hide the default to draw our custom stacked bar)
            if dsc.part == LV_PART_ITEMS && !dsc.rect_dsc.is_null() {
                (*dsc.rect_dsc).bg_opa = LV_OPA_TRANSP as u8;
            }
        }

        if code == EVT_DRAW_PART_END && dsc.part == LV_PART_ITEMS {
            let mut draw_rect_dsc = core::mem::MaybeUninit::<lv_draw_rect_dsc_t>::uninit();
            lv_draw_rect_dsc_init(draw_rect_dsc.as_mut_ptr());
            let draw_rect_dsc_ptr = draw_rect_dsc.as_mut_ptr();
            let h: u32 = ((*dsc.draw_area).y2 - (*dsc.draw_area).y1 + 1) as u32; // same as lv_area_get_height

            let mut a: lv_area_t = lv_area_t {
                x1: (*dsc.draw_area).x1,
                x2: (*dsc.draw_area).x2,
                y1: (*dsc.draw_area).y1,
                y2: (*dsc.draw_area).y1 + 4 + ((DEVICES[dsc.id as usize] * h) / 100) as i16, // +4 to overlap the radius
            };

            // 1. Draw Devices (RED)
            (*draw_rect_dsc_ptr).bg_color = lv_palette_main(PALETTE_RED);
            (*draw_rect_dsc_ptr).radius = 4;
            lv_draw_rect(dsc.draw_ctx, draw_rect_dsc_ptr, &a);

            // 2. Draw Clothes (BLUE)
            a.y1 = a.y2 - 4; // -4 to overlap the radius
            a.y2 = a.y1 + ((CLOTHES[dsc.id as usize] * h) / 100) as i16;
            (*draw_rect_dsc_ptr).bg_color = lv_palette_main(PALETTE_BLUE);
            (*draw_rect_dsc_ptr).radius = 0;
            lv_draw_rect(dsc.draw_ctx, draw_rect_dsc_ptr, &a);

            // 3. Draw Services (GREEN)
            a.y1 = a.y2;
            a.y2 = a.y1 + ((SERVICES[dsc.id as usize] * h) / 100) as i16;

            (*draw_rect_dsc_ptr).bg_color = lv_palette_main(PALETTE_GREEN);
            lv_draw_rect(dsc.draw_ctx, draw_rect_dsc_ptr, &a);
        }
    }
}

#[esp_hal::ram]
extern "C" fn meter1_indic1_anim_cb(var: *mut core::ffi::c_void, v: i32) {
    unsafe {
        let meter1_ptr = METER1_PTR.load(Ordering::Relaxed);
        if !meter1_ptr.is_null() {
            // Update the indicator (var is the indicator pointer)
            lv_meter_set_indicator_end_value(meter1_ptr, var as *mut _, v);

            // Navigate the tree: Parent (Card) -> Child (Label)
            let card = lv_obj_get_parent(meter1_ptr);

            // In LVGL, -1 is the last child, -5 is the 5th from the last.
            let label = lv_obj_get_child(card, -5);

            if !label.is_null() {
                // Update the label text
                let mut s: String<32> = String::new();
                if write!(s, "Revenue: {}\0", v).is_ok() {
                    lv_label_set_text(label, s.as_ptr() as *const _);
                }
            }
        }
    }
}

#[esp_hal::ram]
extern "C" fn meter1_indic2_anim_cb(var: *mut core::ffi::c_void, v: i32) {
    unsafe {
        let meter1_ptr = METER1_PTR.load(Ordering::Relaxed);
        if !meter1_ptr.is_null() {
            // Update the indicator (var is the indicator pointer)
            lv_meter_set_indicator_end_value(meter1_ptr, var as *mut _, v);

            // Navigate the tree: Parent (Card) -> Child (Label)
            let card = lv_obj_get_parent(meter1_ptr);

            // In LVGL, -1 is the last child, -3 is the 3rd from the last.
            let label = lv_obj_get_child(card, -3);

            if !label.is_null() {
                // Update the label text
                let mut s: String<32> = String::new();
                if write!(s, "Sales: {}\0", v).is_ok() {
                    lv_label_set_text(label, s.as_ptr() as *const _);
                }
            }
        }
    }
}

#[esp_hal::ram]
extern "C" fn meter1_indic3_anim_cb(var: *mut core::ffi::c_void, v: i32) {
    unsafe {
        let meter1_ptr = METER1_PTR.load(Ordering::Relaxed);

        if !meter1_ptr.is_null() {
            // Update the indicator (var is the indicator pointer)
            lv_meter_set_indicator_end_value(meter1_ptr, var as *mut _, v);

            // Navigate the tree: Parent (Card) -> Child (Label)
            let card = lv_obj_get_parent(meter1_ptr);

            // In LVGL, -1 is the last child, -1 is the 1 from the last.
            let label = lv_obj_get_child(card, -1);

            if !label.is_null() {
                // Update the label text
                let mut s: String<32> = String::new();
                if write!(s, "Costs: {}\0", v).is_ok() {
                    lv_label_set_text(label, s.as_ptr() as *const _);
                }
            }
        }
    }
}

#[esp_hal::ram]
extern "C" fn meter2_timer_cb(timer: *mut lv_timer_t) {
    let meter2_ptr = METER2_PTR.load(Ordering::Relaxed);
    if meter2_ptr.is_null() {
        return;
    }

    unsafe {
        let user_data = (*timer).user_data;

        if user_data.is_null() {
            return;
        }

        let indics = user_data as *const [AtomicPtr<lv_meter_indicator_t>; 3];

        let mut down1 = DOWN1.load(Ordering::Relaxed);
        let mut session_desktop = SESSION_DESKTOP.load(Ordering::Relaxed);
        if down1 {
            session_desktop = session_desktop.saturating_sub(137); // subtract 137 but won't drop below 0
            if session_desktop < 1400 {
                down1 = false;
            }
        } else {
            session_desktop += 116;
            if session_desktop > 4500 {
                down1 = true;
            }
        }
        DOWN1.store(down1, Ordering::Relaxed);
        SESSION_DESKTOP.store(session_desktop, Ordering::Relaxed);

        let mut down2 = DOWN2.load(Ordering::Relaxed);
        let mut session_tablet = SESSION_TABLET.load(Ordering::Relaxed);
        if down2 {
            session_tablet = session_tablet.saturating_sub(3); // subtract 3 but won't drop below 0
            if session_tablet < 1400 {
                down2 = false;
            }
        } else {
            // -9
            session_tablet += 9;
            if session_tablet > 4500 {
                down2 = true;
            }
        }
        DOWN2.store(down2, Ordering::Relaxed);
        SESSION_TABLET.store(session_tablet, Ordering::Relaxed);

        let mut down3 = DOWN3.load(Ordering::Relaxed);
        let mut session_mobile = SESSION_MOBILE.load(Ordering::Relaxed);
        if down3 {
            session_mobile = session_mobile.saturating_sub(57); // subtract 57 but won't drop below 0
            if session_mobile < 1400 {
                down3 = false;
            }
        } else {
            session_mobile += 76;
            if session_mobile > 4500 {
                down3 = true;
            }
        }
        DOWN3.store(down3, Ordering::Relaxed);
        SESSION_MOBILE.store(session_mobile, Ordering::Relaxed);

        let all: u32 = session_desktop + session_tablet + session_mobile;
        if all == 0 {
            return;
        }

        let pct1: i32 = ((session_desktop * 97) / all) as i32;
        let pct2: i32 = ((session_tablet * 97) / all) as i32;

        // Update the indicators
        let indic0 = (*indics)[0].load(Ordering::Relaxed);
        if !indic0.is_null() {
            lv_meter_set_indicator_start_value(meter2_ptr, indic0, 0);
            lv_meter_set_indicator_end_value(meter2_ptr, indic0, pct1);
        }

        let indic1 = (*indics)[1].load(Ordering::Relaxed);
        if !indic1.is_null() {
            lv_meter_set_indicator_start_value(meter2_ptr, indic1, pct1 + 1);
            lv_meter_set_indicator_end_value(meter2_ptr, indic1, pct1 + 1 + pct2);
        }

        let indic2 = (*indics)[2].load(Ordering::Relaxed);
        if !indic2.is_null() {
            lv_meter_set_indicator_start_value(meter2_ptr, indic2, pct1 + 1 + pct2 + 1);
            lv_meter_set_indicator_end_value(meter2_ptr, indic2, 99);
        }

        // Navigate the tree: Parent (Card) -> Child (Label)
        let card = lv_obj_get_parent(meter2_ptr);

        // In LVGL, -1 is the last child, -5 is the 5th from the last.
        let mut label = lv_obj_get_child(card, -5);
        if !label.is_null() {
            // Update the label text
            let mut s: String<32> = String::new();
            if write!(s, "Desktop: {}\0", session_desktop).is_ok() {
                lv_label_set_text(label, s.as_ptr() as *const _);
            }
        }

        label = lv_obj_get_child(card, -3);
        if !label.is_null() {
            let mut s: String<32> = String::new();
            if write!(s, "Tablet: {}\0", session_tablet).is_ok() {
                lv_label_set_text(label, s.as_ptr() as *const _);
            }
        }

        label = lv_obj_get_child(card, -1);
        if !label.is_null() {
            let mut s: String<32> = String::new();
            if write!(s, "Mobile: {}\0", session_mobile).is_ok() {
                lv_label_set_text(label, s.as_ptr() as *const _);
            }
        }
    }
}

#[esp_hal::ram]
extern "C" fn meter3_anim_cb(var: *mut core::ffi::c_void, v: i32) {
    let meter3_ptr = METER3_PTR.load(Ordering::Relaxed);
    if meter3_ptr.is_null() {
        return;
    }

    unsafe {
        lv_meter_set_indicator_value(meter3_ptr, var as *mut _, v);

        let label = lv_obj_get_child(meter3_ptr, 0);
        if !label.is_null() {
            let mut s: String<32> = String::new();
            if write!(s, "{}\0", v).is_ok() {
                lv_label_set_text(label, s.as_ptr() as *const _);
            }
        }
    }
}

/*******************************************************************************************
 *  LVGL Helpers - mostly static inline code that bindgen did not create from lglg/src
 ******************************************************************************************/

/// This version handles the heapless::String (or anything that is AsRef<[u8]>)
#[inline(always)]
fn to_lv_str(text: impl AsRef<[u8]>) -> *const c_char {
    text.as_ref().as_ptr() as *const c_char
}

#[inline(always)]
fn lv_obj_set_style_pad_all(obj: *mut lv_obj_t, value: lv_coord_t, selector: lv_style_selector_t) {
    unsafe {
        lv_obj_set_style_pad_left(obj, value, selector);
        lv_obj_set_style_pad_right(obj, value, selector);
        lv_obj_set_style_pad_top(obj, value, selector);
        lv_obj_set_style_pad_bottom(obj, value, selector);
    }
}

#[inline(always)]
const fn color_from_rgb(r: u8, g: u8, b: u8) -> lv_color_t {
    // Scale 8-bit colors down to 5-6-5 bit depths
    // Red:   8 bits -> 5 bits (r >> 3)
    // Green: 8 bits -> 6 bits (g >> 2)
    // Blue:  8 bits -> 5 bits (b >> 3)
    let r5 = (r >> 3) as u16;
    let g6 = (g >> 2) as u16;
    let b5 = (b >> 3) as u16;

    // Manually pack the RGB565 bits:
    // Red   is bits 11-15
    // Green is bits 5-10
    // Blue  is bits 0-4
    let full = (r5 << 11) | (g6 << 5) | b5;

    lv_color_t { full }
}

#[inline(always)]
fn lv_dpx(n: i32) -> i32 {
    unsafe {
        // Get the DPI of the default display
        let disp = lv_disp_get_default();
        if disp.is_null() {
            return n;
        }

        let dpi = lv_disp_get_dpi(disp) as i32;

        // Defined in lv_conf.h  #define LV_DPI_DEF 130
        // LVGL uses 130 as the "baseline" DPI for scaling calculations
        // We use (n * dpi + 65) / 130 to handle rounding correctly
        (n * dpi + 65) / 130
    }
}

#[inline(always)]
const fn lv_size_content() -> i16 {
    lv_coord_set_spec(2001)
}

#[inline(always)]
const fn lv_coord_set_spec(v: i16) -> i16 {
    v | LV_COORD_TYPE_SPEC
}

/// Convert a percentage (0-100) to an LVGL special coordinate
#[inline(always)]
const fn lv_pct(x: i16) -> i16 {
    if x < 0 {
        lv_coord_set_spec(1000 - x)
    } else {
        lv_coord_set_spec(x)
    }
}

#[inline(always)]
fn set_random_values(
    obj: *mut lv_obj_t,
    ser: *mut lv_chart_series_t,
    count: u32,
    min: i32,
    max: i32,
) {
    for _ in 0..count {
        unsafe {
            let val = lv_rand(min as u32, max as u32);
            lv_chart_set_next_value(obj, ser, val as lv_coord_t);
        }
    }
}

/// Get the width of an area
#[inline(always)]
fn lv_area_get_width(area: &lv_area_t) -> i16 {
    area.x2 - area.x1 + 1
}

/// Get the height of an area
#[inline(always)]
fn lv_area_get_height(area: &lv_area_t) -> i16 {
    area.y2 - area.y1 + 1
}

// To use a custom font or image you must create an unsafe extern "C" like below.
// This must match the name used in the custom font C file exactly
// Multiple custom fonts can be added by repeating this pattern with different names and C files.
// For example:
// unsafe extern "C" {
//     pub static gotham_bold_80: lv_font_t;
//     pub static gotham_bold_40: lv_font_t;
//
//     // You can even mix types in here
//     pub static img_hand: lv_img_dsc_t;
// }
unsafe extern "C" {
    pub static img_lvgl_logo: lv_img_dsc_t;
    pub static img_demo_widgets_avatar: lv_img_dsc_t;
    pub static img_clothes: lv_img_dsc_t;
}
