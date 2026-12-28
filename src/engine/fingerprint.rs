use serde_json::Value;

#[derive(Clone)]
pub struct Fingerprint {
    pub window: Window,
}

#[derive(Debug, Clone, Default)]
pub struct Window {
    pub navigator: Navigator,
    pub origin: String,
    pub screen: Screen,
    pub inner_width: i32,
    pub inner_height: i32,
    pub scroll_x: f64,
    pub page_x_offset: f64,
    pub scroll_y: f64,
    pub page_y_offset: f64,
    pub visual_viewport: VisualViewport,
    pub screen_x: i32,
    pub screen_y: i32,
    pub outer_width: i32,
    pub outer_height: i32,
    pub device_pixel_ratio: f64,
    pub orientation: i32,
    pub offscreen_buffering: bool,
    pub screen_left: i32,
    pub screen_top: i32,
    pub credentialless: bool,
}

#[derive(Debug, Clone, Default)]
pub struct VisualViewport {
    pub offset_left: f64,
    pub offset_top: f64,
    pub page_left: f64,
    pub page_top: f64,
    pub width: f64,
    pub height: f64,
    pub scale: f64,
}


#[derive(Debug, Clone, Default)]
pub struct Screen {
    pub avail_width: i32,
    pub avail_height: i32,
    pub width: i32,
    pub height: i32,
    pub color_depth: u32,
    pub pixel_depth: u32,
    pub avail_left: i32,
    pub avail_top: i32,
    pub is_extended: bool,
    pub orientation: ScreenOrientation,
}

#[derive(Debug, Clone, Default)]
pub struct ScreenOrientation {
    pub angle: u16,
    pub _type: String,
}

#[derive(Debug, Clone, Default)]
pub struct Navigator {
    pub max_touch_points: i32,
    pub vendor_sub: String,
    pub product_sub: String,
    pub vendor: String,
    pub cpu_performance: u16,
    pub hardware_concurrency: u64,
    pub cookie_enabled: bool,
    pub device_memory: f64,
    pub app_code_name: String,
    pub app_name: String,
    pub app_version: String,
    pub platform: String,
    pub product: String,
    pub user_agent: String,
    pub language: String,
    pub languages: Vec<String>,
    pub on_line: bool,
    pub webdriver: bool,
    pub user_agent_data: NavigatorUAData,
    pub plugins: PluginArray,
    pub mime_types: MimeTypeArray,
    pub pdf_viewer_enabled: bool,
    pub connection: NetworkInformation,
    pub gpu: GPU,
}

#[derive(Debug, Clone, Default)]
pub struct GPU {
    pub wgsl_language_features: WGSLLanguageFeatures,
}

#[derive(Debug, Clone, Default)]
pub struct WGSLLanguageFeatures {}

#[derive(Debug, Clone, Default)]
pub struct NetworkInformation {
    pub connection_type: String,
    pub downlink_max: String,
    pub onchange: String,
    pub effective_type: String,
    pub rtt: String,
    pub downlink: String,
    pub save_data: bool,
}

#[derive(Debug, Clone, Default)]
pub struct NavigatorUAData {
    pub brands: Vec<Value>,
    pub mobile: bool,
    pub platform: String,
}

#[derive(Debug, Clone, Default)]
pub struct PluginArray {
    pub length: u32,
}

#[derive(Debug, Clone, Default)]
pub struct MimeTypeArray {
    pub length: u32,
}
