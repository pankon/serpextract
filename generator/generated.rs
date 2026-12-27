// Generated from WebIDL. Do not edit.

#[derive(Debug, Clone, Default)]
pub struct ANGLEInstancedArrays {
}

#[derive(Debug, Clone, Default)]
pub struct AbortController {
    pub signal: AbortSignal,
}

#[derive(Debug, Clone, Default)]
pub struct AbortPaymentEvent {
}

#[derive(Debug, Clone, Default)]
pub struct AbortSignal {
    pub aborted: bool,
    pub onabort: EventHandler,
}

#[derive(Debug, Clone, Default)]
pub struct AbsoluteOrientationSensor {
}

#[derive(Debug, Clone, Default)]
pub struct AbstractRange {
    pub start_container: Node,
    pub start_offset: u32,
    pub end_container: Node,
    pub end_offset: u32,
    pub collapsed: bool,
}

#[derive(Debug, Clone, Default)]
pub struct Accelerometer {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

#[derive(Debug, Clone, Default)]
pub struct Ads {
}

#[derive(Debug, Clone, Default)]
pub struct AmbientLightSensor {
    pub illuminance: f64,
}

#[derive(Debug, Clone, Default)]
pub struct AnalyserNode {
    pub fft_size: u32,
    pub frequency_bin_count: u32,
    pub min_decibels: f64,
    pub max_decibels: f64,
    pub smoothing_time_constant: f64,
}

#[derive(Debug, Clone, Default)]
pub struct Android {
    pub webview: WebView,
}

#[derive(Debug, Clone, Default)]
pub struct Animation {
    pub effect: AnimationEffect,
    pub timeline: AnimationTimeline,
    pub start_time: CSSNumberish,
    pub current_time: CSSNumberish,
    pub overall_progress: f64,
    pub playback_rate: f64,
    pub play_state: AnimationPlayState,
    pub replace_state: ReplaceState,
    pub pending: bool,
    pub id: String,
    pub onfinish: EventHandler,
    pub oncancel: EventHandler,
    pub onremove: EventHandler,
}

#[derive(Debug, Clone, Default)]
pub struct AnimationEffect {
}

#[derive(Debug, Clone, Default)]
pub struct AnimationEvent {
    pub animation_name: String,
    pub elapsed_time: f64,
    pub pseudo_element: String,
    pub pseudo_target: CSSPseudoElement,
}

#[derive(Debug, Clone, Default)]
pub struct AnimationPlaybackEvent {
    pub current_time: CSSNumberish,
    pub timeline_time: CSSNumberish,
}

#[derive(Debug, Clone, Default)]
pub struct AnimationTimeline {
    pub current_time: CSSNumberish,
    pub duration: CSSNumberish,
}

#[derive(Debug, Clone, Default)]
pub struct AnimationTrigger {
}

#[derive(Debug, Clone, Default)]
pub struct AnimationWorkletGlobalScope {
}

#[derive(Debug, Clone, Default)]
pub struct Attr {
    pub namespace_u_r_i: String,
    pub prefix: String,
    pub local_name: String,
    pub name: String,
    pub value: String,
    pub owner_element: Element,
    pub specified: bool,
}

#[derive(Debug, Clone, Default)]
pub struct AudioBuffer {
    pub length: u32,
    pub duration: f64,
    pub sample_rate: f64,
    pub number_of_channels: u32,
}

#[derive(Debug, Clone, Default)]
pub struct AudioBufferSourceNode {
    pub buffer: AudioBuffer,
    pub playback_rate: AudioParam,
    pub detune: AudioParam,
    pub loop: bool,
    pub loop_start: f64,
    pub loop_end: f64,
}

#[derive(Debug, Clone, Default)]
pub struct AudioContext {
    pub base_latency: f64,
    pub output_latency: f64,
    pub onsinkchange: EventHandler,
    pub onerror: EventHandler,
    pub playback_stats: AudioPlaybackStats,
    pub playout_stats: AudioPlayoutStats,
}

#[derive(Debug, Clone, Default)]
pub struct AudioData {
    pub format: AudioSampleFormat,
    pub sample_rate: f64,
    pub number_of_frames: u32,
    pub number_of_channels: u32,
    pub duration: u64,
    pub timestamp: i64,
}

#[derive(Debug, Clone, Default)]
pub struct AudioDecoder {
    pub decode_queue_size: u32,
    pub ondequeue: EventHandler,
    pub state: CodecState,
}

#[derive(Debug, Clone, Default)]
pub struct AudioDestinationNode {
    pub max_channel_count: u32,
}

#[derive(Debug, Clone, Default)]
pub struct AudioEncoder {
    pub encode_queue_size: u32,
    pub ondequeue: EventHandler,
    pub state: CodecState,
}

#[derive(Debug, Clone, Default)]
pub struct AudioListener {
    pub position_x: AudioParam,
    pub position_y: AudioParam,
    pub position_z: AudioParam,
    pub forward_x: AudioParam,
    pub forward_y: AudioParam,
    pub forward_z: AudioParam,
    pub up_x: AudioParam,
    pub up_y: AudioParam,
    pub up_z: AudioParam,
}

#[derive(Debug, Clone, Default)]
pub struct AudioNode {
    pub context: BaseAudioContext,
    pub number_of_inputs: u32,
    pub number_of_outputs: u32,
    pub channel_count: u32,
    pub channel_count_mode: ChannelCountMode,
    pub channel_interpretation: ChannelInterpretation,
}

#[derive(Debug, Clone, Default)]
pub struct AudioParam {
    pub value: f64,
    pub automation_rate: AutomationRate,
    pub default_value: f64,
    pub min_value: f64,
    pub max_value: f64,
}

#[derive(Debug, Clone, Default)]
pub struct AudioParamMap {
}

#[derive(Debug, Clone, Default)]
pub struct AudioPlaybackStats {
    pub underrun_duration: f64,
    pub underrun_events: u32,
    pub total_duration: f64,
    pub average_latency: f64,
    pub minimum_latency: f64,
    pub maximum_latency: f64,
}

#[derive(Debug, Clone, Default)]
pub struct AudioPlayoutStats {
    pub fallback_frames_duration: DOMHighResTimeStamp,
    pub fallback_frames_events: u32,
    pub total_frames_duration: DOMHighResTimeStamp,
    pub average_latency: DOMHighResTimeStamp,
    pub minimum_latency: DOMHighResTimeStamp,
    pub maximum_latency: DOMHighResTimeStamp,
}

#[derive(Debug, Clone, Default)]
pub struct AudioProcessingEvent {
    pub playback_time: f64,
    pub input_buffer: AudioBuffer,
    pub output_buffer: AudioBuffer,
}

#[derive(Debug, Clone, Default)]
pub struct AudioScheduledSourceNode {
    pub onended: EventHandler,
}

#[derive(Debug, Clone, Default)]
pub struct AudioSinkInfo {
    pub type: AudioSinkType,
}

#[derive(Debug, Clone, Default)]
pub struct AudioTrack {
    pub id: String,
    pub kind: String,
    pub label: String,
    pub language: String,
    pub enabled: bool,
    pub source_buffer: SourceBuffer,
}

#[derive(Debug, Clone, Default)]
pub struct AudioTrackList {
    pub length: u32,
    pub onchange: EventHandler,
    pub onaddtrack: EventHandler,
    pub onremovetrack: EventHandler,
}

#[derive(Debug, Clone, Default)]
pub struct AudioWorklet {
}

#[derive(Debug, Clone, Default)]
pub struct AudioWorkletGlobalScope {
    pub current_frame: u64,
    pub current_time: f64,
    pub sample_rate: f64,
    pub render_quantum_size: u32,
}

#[derive(Debug, Clone, Default)]
pub struct AudioWorkletNode {
    pub parameters: AudioParamMap,
    pub port: MessagePort,
    pub onprocessorerror: EventHandler,
}

#[derive(Debug, Clone, Default)]
pub struct AudioWorkletProcessor {
    pub port: MessagePort,
}

#[derive(Debug, Clone, Default)]
pub struct AuthenticatorAssertionResponse {
}

#[derive(Debug, Clone, Default)]
pub struct AuthenticatorAttestationResponse {
}

#[derive(Debug, Clone, Default)]
pub struct AuthenticatorResponse {
}

#[derive(Debug, Clone, Default)]
pub struct AutofillEvent {
    pub autofill_values: Vec<AutofillFieldData>,
    pub refill: AutofillRefillCallback,
}

#[derive(Debug, Clone, Default)]
pub struct BackForwardCacheRestoration {
    pub pageshow_event_start: DOMHighResTimeStamp,
    pub pageshow_event_end: DOMHighResTimeStamp,
}

#[derive(Debug, Clone, Default)]
pub struct BackgroundFetchEvent {
    pub registration: BackgroundFetchRegistration,
}

#[derive(Debug, Clone, Default)]
pub struct BackgroundFetchManager {
}

#[derive(Debug, Clone, Default)]
pub struct BackgroundFetchRecord {
    pub request: Request,
}

#[derive(Debug, Clone, Default)]
pub struct BackgroundFetchRegistration {
    pub id: String,
    pub upload_total: u64,
    pub uploaded: u64,
    pub download_total: u64,
    pub downloaded: u64,
    pub result: BackgroundFetchResult,
    pub failure_reason: BackgroundFetchFailureReason,
    pub records_available: bool,
    pub onprogress: EventHandler,
}

#[derive(Debug, Clone, Default)]
pub struct BackgroundFetchUpdateUIEvent {
}

#[derive(Debug, Clone, Default)]
pub struct BarProp {
    pub visible: bool,
}

#[derive(Debug, Clone, Default)]
pub struct BarcodeDetector {
}

#[derive(Debug, Clone, Default)]
pub struct BaseAudioContext {
    pub destination: AudioDestinationNode,
    pub sample_rate: f64,
    pub current_time: f64,
    pub listener: AudioListener,
    pub state: AudioContextState,
    pub render_quantum_size: u32,
    pub audio_worklet: AudioWorklet,
    pub onstatechange: EventHandler,
}

#[derive(Debug, Clone, Default)]
pub struct BatteryManager {
    pub charging: bool,
    pub charging_time: f64,
    pub discharging_time: f64,
    pub level: f64,
    pub onchargingchange: EventHandler,
    pub onchargingtimechange: EventHandler,
    pub ondischargingtimechange: EventHandler,
    pub onlevelchange: EventHandler,
}

#[derive(Debug, Clone, Default)]
pub struct BeforeInstallPromptEvent {
    pub platforms: Vec<String>,
}

#[derive(Debug, Clone, Default)]
pub struct BeforeUnloadEvent {
    pub return_value: String,
}

#[derive(Debug, Clone, Default)]
pub struct BiquadFilterNode {
    pub type: BiquadFilterType,
    pub frequency: AudioParam,
    pub detune: AudioParam,
    pub q: AudioParam,
    pub gain: AudioParam,
}

#[derive(Debug, Clone, Default)]
pub struct Blob {
    pub size: u64,
    pub type: String,
}

#[derive(Debug, Clone, Default)]
pub struct BlobEvent {
    pub data: Blob,
    pub timecode: DOMHighResTimeStamp,
}

#[derive(Debug, Clone, Default)]
pub struct Bluetooth {
    pub onadvertisementreceived: EventHandler,
}

#[derive(Debug, Clone, Default)]
pub struct BluetoothAdvertisingEvent {
    pub device: BluetoothDevice,
    pub uuids: Vec<UUID>,
    pub name: String,
    pub appearance: u16,
    pub manufacturer_data: BluetoothManufacturerDataMap,
    pub service_data: BluetoothServiceDataMap,
}

#[derive(Debug, Clone, Default)]
pub struct BluetoothCharacteristicProperties {
    pub broadcast: bool,
    pub read: bool,
    pub write_without_response: bool,
    pub write: bool,
    pub notify: bool,
    pub indicate: bool,
    pub authenticated_signed_writes: bool,
    pub reliable_write: bool,
    pub writable_auxiliaries: bool,
}

#[derive(Debug, Clone, Default)]
pub struct BluetoothDevice {
    pub id: String,
    pub name: String,
    pub gatt: BluetoothRemoteGATTServer,
    pub watching_advertisements: bool,
    pub onadvertisementreceived: EventHandler,
    pub ongattserverdisconnected: EventHandler,
}

#[derive(Debug, Clone, Default)]
pub struct BluetoothLEScan {
    pub filters: Vec<BluetoothLEScanFilterInit>,
    pub keep_repeated_devices: bool,
    pub accept_all_advertisements: bool,
    pub active: bool,
}

#[derive(Debug, Clone, Default)]
pub struct BluetoothManufacturerDataMap {
}

#[derive(Debug, Clone, Default)]
pub struct BluetoothRemoteGATTCharacteristic {
    pub service: BluetoothRemoteGATTService,
    pub uuid: UUID,
    pub properties: BluetoothCharacteristicProperties,
    pub oncharacteristicvaluechanged: EventHandler,
}

#[derive(Debug, Clone, Default)]
pub struct BluetoothRemoteGATTDescriptor {
    pub characteristic: BluetoothRemoteGATTCharacteristic,
    pub uuid: UUID,
}

#[derive(Debug, Clone, Default)]
pub struct BluetoothRemoteGATTServer {
    pub device: BluetoothDevice,
    pub connected: bool,
}

#[derive(Debug, Clone, Default)]
pub struct BluetoothRemoteGATTService {
    pub device: BluetoothDevice,
    pub uuid: UUID,
    pub is_primary: bool,
}

#[derive(Debug, Clone, Default)]
pub struct BluetoothServiceDataMap {
}

#[derive(Debug, Clone, Default)]
pub struct BluetoothUUID {
}

#[derive(Debug, Clone, Default)]
pub struct BroadcastChannel {
    pub name: String,
    pub onmessage: EventHandler,
    pub onmessageerror: EventHandler,
}

#[derive(Debug, Clone, Default)]
pub struct BrowserCaptureMediaStreamTrack {
}

#[derive(Debug, Clone, Default)]
pub struct ByteLengthQueuingStrategy {
    pub high_water_mark: f64,
}

#[derive(Debug, Clone, Default)]
pub struct CDATASection {
}

#[derive(Debug, Clone, Default)]
pub struct CSPViolationReportBody {
    pub document_u_r_l: String,
    pub referrer: String,
    pub blocked_u_r_l: String,
    pub effective_directive: String,
    pub original_policy: String,
    pub source_file: String,
    pub sample: String,
    pub disposition: SecurityPolicyViolationEventDisposition,
    pub status_code: u16,
    pub line_number: u32,
    pub column_number: u32,
    pub url_hash: String,
    pub eval_hash: String,
}

#[derive(Debug, Clone, Default)]
pub struct CSSAnimation {
    pub animation_name: CSSOMString,
}

#[derive(Debug, Clone, Default)]
pub struct CSSApplyMixinRule {
    pub name: CSSOMString,
}

#[derive(Debug, Clone, Default)]
pub struct CSSColorValue {
}

#[derive(Debug, Clone, Default)]
pub struct CSSConditionRule {
    pub condition_text: String,
}

#[derive(Debug, Clone, Default)]
pub struct CSSContainerRule {
    pub container_name: String,
    pub container_query: String,
    pub conditions: Vec<CSSContainerCondition>,
}

#[derive(Debug, Clone, Default)]
pub struct CSSContentsMixinRule {
}

#[derive(Debug, Clone, Default)]
pub struct CSSCounterStyleRule {
    pub name: CSSOMString,
    pub system: CSSOMString,
    pub symbols: CSSOMString,
    pub additive_symbols: CSSOMString,
    pub negative: CSSOMString,
    pub prefix: CSSOMString,
    pub suffix: CSSOMString,
    pub range: CSSOMString,
    pub pad: CSSOMString,
    pub speak_as: CSSOMString,
    pub fallback: CSSOMString,
}

#[derive(Debug, Clone, Default)]
pub struct CSSCustomMediaRule {
    pub name: CSSOMString,
    pub query: CustomMediaQuery,
}

#[derive(Debug, Clone, Default)]
pub struct CSSFontFaceRule {
    pub style: CSSStyleDeclaration,
}

#[derive(Debug, Clone, Default)]
pub struct CSSFontFeatureValuesMap {
}

#[derive(Debug, Clone, Default)]
pub struct CSSFontFeatureValuesRule {
    pub font_family: CSSOMString,
    pub annotation: CSSFontFeatureValuesMap,
    pub ornaments: CSSFontFeatureValuesMap,
    pub stylistic: CSSFontFeatureValuesMap,
    pub swash: CSSFontFeatureValuesMap,
    pub character_variant: CSSFontFeatureValuesMap,
    pub styleset: CSSFontFeatureValuesMap,
}

#[derive(Debug, Clone, Default)]
pub struct CSSFontPaletteValuesRule {
    pub name: CSSOMString,
    pub font_family: CSSOMString,
    pub base_palette: CSSOMString,
    pub override_colors: CSSOMString,
}

#[derive(Debug, Clone, Default)]
pub struct CSSFunctionDeclarations {
    pub style: CSSFunctionDescriptors,
}

#[derive(Debug, Clone, Default)]
pub struct CSSFunctionDescriptors {
    pub result: CSSOMString,
}

#[derive(Debug, Clone, Default)]
pub struct CSSFunctionRule {
    pub name: CSSOMString,
    pub return_type: CSSOMString,
}

#[derive(Debug, Clone, Default)]
pub struct CSSGroupingRule {
    pub css_rules: CSSRuleList,
}

#[derive(Debug, Clone, Default)]
pub struct CSSHSL {
    pub h: CSSNumericValue,
    pub s: CSSNumberish,
    pub l: CSSNumberish,
    pub alpha: CSSNumberish,
}

#[derive(Debug, Clone, Default)]
pub struct CSSHWB {
    pub h: CSSNumericValue,
    pub w: CSSNumberish,
    pub b: CSSNumberish,
    pub alpha: CSSNumberish,
}

#[derive(Debug, Clone, Default)]
pub struct CSSImageValue {
}

#[derive(Debug, Clone, Default)]
pub struct CSSImportRule {
    pub href: String,
    pub media: MediaList,
    pub style_sheet: CSSStyleSheet,
    pub layer_name: CSSOMString,
    pub supports_text: CSSOMString,
}

#[derive(Debug, Clone, Default)]
pub struct CSSKeyframeRule {
    pub key_text: String,
    pub style: CSSStyleDeclaration,
}

#[derive(Debug, Clone, Default)]
pub struct CSSKeyframesRule {
    pub name: String,
    pub css_rules: CSSRuleList,
    pub length: u32,
}

#[derive(Debug, Clone, Default)]
pub struct CSSKeywordValue {
    pub value: CSSOMString,
}

#[derive(Debug, Clone, Default)]
pub struct CSSLayerBlockRule {
    pub name: CSSOMString,
}

#[derive(Debug, Clone, Default)]
pub struct CSSLayerStatementRule {
    pub name_list: Vec<CSSOMString>,
}

#[derive(Debug, Clone, Default)]
pub struct CSSMarginRule {
    pub name: String,
    pub style: CSSStyleDeclaration,
}

#[derive(Debug, Clone, Default)]
pub struct CSSMathClamp {
    pub lower: CSSNumberish,
    pub value: CSSNumberish,
    pub upper: CSSNumberish,
}

#[derive(Debug, Clone, Default)]
pub struct CSSMathInvert {
    pub value: CSSNumberish,
}

#[derive(Debug, Clone, Default)]
pub struct CSSMathMax {
    pub values: CSSNumericArray,
}

#[derive(Debug, Clone, Default)]
pub struct CSSMathMin {
    pub values: CSSNumericArray,
}

#[derive(Debug, Clone, Default)]
pub struct CSSMathNegate {
    pub value: CSSNumberish,
}

#[derive(Debug, Clone, Default)]
pub struct CSSMathProduct {
    pub values: CSSNumericArray,
}

#[derive(Debug, Clone, Default)]
pub struct CSSMathRandom {
    pub base_value: f64,
    pub min: CSSNumericValue,
    pub max: CSSNumericValue,
    pub step: CSSNumericValue,
}

#[derive(Debug, Clone, Default)]
pub struct CSSMathSum {
    pub values: CSSNumericArray,
}

#[derive(Debug, Clone, Default)]
pub struct CSSMathValue {
    pub operator: CSSMathOperator,
}

#[derive(Debug, Clone, Default)]
pub struct CSSMatrixComponent {
    pub matrix: DOMMatrix,
}

#[derive(Debug, Clone, Default)]
pub struct CSSMediaRule {
    pub media: MediaList,
}

#[derive(Debug, Clone, Default)]
pub struct CSSMixinRule {
    pub name: CSSOMString,
}

#[derive(Debug, Clone, Default)]
pub struct CSSNamespaceRule {
    pub namespace_u_r_i: String,
    pub prefix: String,
}

#[derive(Debug, Clone, Default)]
pub struct CSSNavigationRule {
}

#[derive(Debug, Clone, Default)]
pub struct CSSNestedDeclarations {
    pub style: CSSStyleDeclaration,
}

#[derive(Debug, Clone, Default)]
pub struct CSSNestedDeclarationsRule {
    pub selector_text: String,
    pub style: CSSStyleDeclaration,
    pub style_map: StylePropertyMap,
}

#[derive(Debug, Clone, Default)]
pub struct CSSNumericArray {
    pub length: u32,
}

#[derive(Debug, Clone, Default)]
pub struct CSSNumericValue {
}

#[derive(Debug, Clone, Default)]
pub struct CSSPageRule {
    pub selector_text: String,
    pub style: CSSStyleDeclaration,
}

#[derive(Debug, Clone, Default)]
pub struct CSSPerspective {
    pub length: CSSPerspectiveValue,
}

#[derive(Debug, Clone, Default)]
pub struct CSSPositionTryDescriptors {
    pub margin: CSSOMString,
    pub margin_top: CSSOMString,
    pub margin_right: CSSOMString,
    pub margin_bottom: CSSOMString,
    pub margin_left: CSSOMString,
    pub margin_block: CSSOMString,
    pub margin_block_start: CSSOMString,
    pub margin_block_end: CSSOMString,
    pub margin_inline: CSSOMString,
    pub margin_inline_start: CSSOMString,
    pub margin_inline_end: CSSOMString,
    pub margin-top: CSSOMString,
    pub margin-right: CSSOMString,
    pub margin-bottom: CSSOMString,
    pub margin-left: CSSOMString,
    pub margin-block: CSSOMString,
    pub margin-block-start: CSSOMString,
    pub margin-block-end: CSSOMString,
    pub margin-inline: CSSOMString,
    pub margin-inline-start: CSSOMString,
    pub margin-inline-end: CSSOMString,
    pub inset: CSSOMString,
    pub inset_block: CSSOMString,
    pub inset_block_start: CSSOMString,
    pub inset_block_end: CSSOMString,
    pub inset_inline: CSSOMString,
    pub inset_inline_start: CSSOMString,
    pub inset_inline_end: CSSOMString,
    pub top: CSSOMString,
    pub left: CSSOMString,
    pub right: CSSOMString,
    pub bottom: CSSOMString,
    pub inset-block: CSSOMString,
    pub inset-block-start: CSSOMString,
    pub inset-block-end: CSSOMString,
    pub inset-inline: CSSOMString,
    pub inset-inline-start: CSSOMString,
    pub inset-inline-end: CSSOMString,
    pub width: CSSOMString,
    pub min_width: CSSOMString,
    pub max_width: CSSOMString,
    pub height: CSSOMString,
    pub min_height: CSSOMString,
    pub max_height: CSSOMString,
    pub block_size: CSSOMString,
    pub min_block_size: CSSOMString,
    pub max_block_size: CSSOMString,
    pub inline_size: CSSOMString,
    pub min_inline_size: CSSOMString,
    pub max_inline_size: CSSOMString,
    pub min-width: CSSOMString,
    pub max-width: CSSOMString,
    pub min-height: CSSOMString,
    pub max-height: CSSOMString,
    pub block-size: CSSOMString,
    pub min-block-size: CSSOMString,
    pub max-block-size: CSSOMString,
    pub inline-size: CSSOMString,
    pub min-inline-size: CSSOMString,
    pub max-inline-size: CSSOMString,
    pub place_self: CSSOMString,
    pub align_self: CSSOMString,
    pub justify_self: CSSOMString,
    pub place-self: CSSOMString,
    pub align-self: CSSOMString,
    pub justify-self: CSSOMString,
    pub position_anchor: CSSOMString,
    pub position-anchor: CSSOMString,
    pub position_area: CSSOMString,
    pub position-area: CSSOMString,
}

#[derive(Debug, Clone, Default)]
pub struct CSSPositionTryRule {
    pub name: CSSOMString,
    pub style: CSSStyleDeclaration,
}

#[derive(Debug, Clone, Default)]
pub struct CSSPositionValue {
    pub x: CSSNumericValue,
    pub y: CSSNumericValue,
}

#[derive(Debug, Clone, Default)]
pub struct CSSPropertyRule {
    pub name: CSSOMString,
    pub syntax: CSSOMString,
    pub inherits: bool,
    pub initial_value: CSSOMString,
}

#[derive(Debug, Clone, Default)]
pub struct CSSPseudoElement {
    pub type: CSSOMString,
    pub element: Element,
}

#[derive(Debug, Clone, Default)]
pub struct CSSRGB {
    pub r: CSSNumberish,
    pub g: CSSNumberish,
    pub b: CSSNumberish,
    pub alpha: CSSNumberish,
}

#[derive(Debug, Clone, Default)]
pub struct CSSResultRule {
}

#[derive(Debug, Clone, Default)]
pub struct CSSRotate {
    pub angle: CSSNumericValue,
    pub x: CSSNumberish,
    pub y: CSSNumberish,
    pub z: CSSNumberish,
}

#[derive(Debug, Clone, Default)]
pub struct CSSRouteRule {
}

#[derive(Debug, Clone, Default)]
pub struct CSSRule {
    pub type: u16,
    pub css_text: String,
    pub parent_rule: CSSRule,
    pub parent_style_sheet: CSSStyleSheet,
}

#[derive(Debug, Clone, Default)]
pub struct CSSRuleList {
    pub length: u32,
}

#[derive(Debug, Clone, Default)]
pub struct CSSScale {
    pub x: CSSNumberish,
    pub y: CSSNumberish,
    pub z: CSSNumberish,
}

#[derive(Debug, Clone, Default)]
pub struct CSSScopeRule {
    pub start: CSSOMString,
    pub end: CSSOMString,
}

#[derive(Debug, Clone, Default)]
pub struct CSSSkew {
    pub ax: CSSNumericValue,
    pub ay: CSSNumericValue,
}

#[derive(Debug, Clone, Default)]
pub struct CSSSkewX {
    pub ax: CSSNumericValue,
}

#[derive(Debug, Clone, Default)]
pub struct CSSSkewY {
    pub ay: CSSNumericValue,
}

#[derive(Debug, Clone, Default)]
pub struct CSSStartingStyleRule {
}

#[derive(Debug, Clone, Default)]
pub struct CSSStyleDeclaration {
    pub css_text: String,
    pub length: u32,
    pub parent_rule: CSSRule,
    pub css_float: String,
}

#[derive(Debug, Clone, Default)]
pub struct CSSStyleRule {
    pub selector_text: String,
    pub style: CSSStyleDeclaration,
    pub style_map: StylePropertyMap,
    pub css_rules: CSSRuleList,
}

#[derive(Debug, Clone, Default)]
pub struct CSSStyleSheet {
    pub owner_rule: CSSRule,
    pub css_rules: CSSRuleList,
    pub rules: CSSRuleList,
}

#[derive(Debug, Clone, Default)]
pub struct CSSStyleValue {
}

#[derive(Debug, Clone, Default)]
pub struct CSSSupportsRule {
}

#[derive(Debug, Clone, Default)]
pub struct CSSTransformComponent {
    pub is2_d: bool,
}

#[derive(Debug, Clone, Default)]
pub struct CSSTransformValue {
    pub length: u32,
    pub is2_d: bool,
}

#[derive(Debug, Clone, Default)]
pub struct CSSTransition {
    pub transition_property: CSSOMString,
}

#[derive(Debug, Clone, Default)]
pub struct CSSTranslate {
    pub x: CSSNumericValue,
    pub y: CSSNumericValue,
    pub z: CSSNumericValue,
}

#[derive(Debug, Clone, Default)]
pub struct CSSUnitValue {
    pub value: f64,
    pub unit: CSSOMString,
}

#[derive(Debug, Clone, Default)]
pub struct CSSUnparsedValue {
    pub length: u32,
}

#[derive(Debug, Clone, Default)]
pub struct CSSVariableReferenceValue {
    pub variable: CSSOMString,
    pub fallback: CSSUnparsedValue,
}

#[derive(Debug, Clone, Default)]
pub struct CSSViewTransitionRule {
    pub navigation: CSSOMString,
    pub types: Vec<CSSOMString>,
}

#[derive(Debug, Clone, Default)]
pub struct Cache {
}

#[derive(Debug, Clone, Default)]
pub struct CacheStorage {
}

#[derive(Debug, Clone, Default)]
pub struct CallbackFunctionTest {
}

#[derive(Debug, Clone, Default)]
pub struct CanMakePaymentEvent {
}

#[derive(Debug, Clone, Default)]
pub struct CanvasCaptureMediaStreamTrack {
    pub canvas: HTMLCanvasElement,
}

#[derive(Debug, Clone, Default)]
pub struct CanvasFilter {
}

#[derive(Debug, Clone, Default)]
pub struct CanvasGradient {
    pub color_interpolation_method: ColorInterpolationMethod,
    pub hue_interpolation_method: HueInterpolationMethod,
    pub premultiplied_alpha: bool,
}

#[derive(Debug, Clone, Default)]
pub struct CanvasPaintEvent {
    pub changed_elements: Vec<Element>,
}

#[derive(Debug, Clone, Default)]
pub struct CanvasPattern {
}

#[derive(Debug, Clone, Default)]
pub struct CanvasRenderingContext2D {
    pub canvas: HTMLCanvasElement,
    pub lang: String,
    pub font: String,
    pub text_align: CanvasTextAlign,
    pub text_baseline: CanvasTextBaseline,
    pub direction: CanvasDirection,
    pub font_kerning: CanvasFontKerning,
    pub font_stretch: CanvasFontStretch,
    pub font_variant_caps: CanvasFontVariantCaps,
    pub letter_spacing: String,
    pub text_rendering: CanvasTextRendering,
    pub word_spacing: String,
    pub global_alpha: f64,
    pub global_composite_operation: String,
    pub global_h_d_r_headroom: f64,
    pub image_smoothing_enabled: bool,
    pub image_smoothing_quality: ImageSmoothingQuality,
    pub shadow_offset_x: f64,
    pub shadow_offset_y: f64,
    pub shadow_blur: f64,
    pub shadow_color: String,
    pub line_width: f64,
    pub line_cap: String,
    pub line_join: String,
    pub miter_limit: f64,
    pub line_dash_offset: f64,
}

#[derive(Debug, Clone, Default)]
pub struct CaptureController {
    pub oncapturedmousechange: EventHandler,
    pub zoom_level: i32,
    pub onzoomlevelchange: EventHandler,
}

#[derive(Debug, Clone, Default)]
pub struct CapturedMouseEvent {
    pub surface_x: i32,
    pub surface_y: i32,
}

#[derive(Debug, Clone, Default)]
pub struct CaretPosition {
    pub offset_node: Node,
    pub offset: u32,
}

#[derive(Debug, Clone, Default)]
pub struct ChannelMergerNode {
}

#[derive(Debug, Clone, Default)]
pub struct ChannelSplitterNode {
}

#[derive(Debug, Clone, Default)]
pub struct ChapterInformation {
    pub title: String,
    pub start_time: f64,
    pub artwork: Vec<MediaImage>,
}

#[derive(Debug, Clone, Default)]
pub struct CharacterBoundsUpdateEvent {
    pub range_start: u32,
    pub range_end: u32,
}

#[derive(Debug, Clone, Default)]
pub struct CharacterData {
    pub data: String,
    pub length: u32,
    pub previous_element_sibling: Element,
    pub next_element_sibling: Element,
}

#[derive(Debug, Clone, Default)]
pub struct ChromeOS {
    pub isolated_web_app: IsolatedWebApp,
    pub kiosk: CrosKiosk,
}

#[derive(Debug, Clone, Default)]
pub struct Classifier {
    pub input_quota: f64,
}

#[derive(Debug, Clone, Default)]
pub struct Client {
    pub url: String,
    pub id: String,
    pub type: ClientType,
    pub frame_type: ContextFrameType,
    pub lifecycle_state: ClientLifecycleState,
}

#[derive(Debug, Clone, Default)]
pub struct Clients {
}

#[derive(Debug, Clone, Default)]
pub struct Clipboard {
    pub onclipboardchange: EventHandler,
}

#[derive(Debug, Clone, Default)]
pub struct ClipboardChangeEvent {
    pub types: Vec<String>,
}

#[derive(Debug, Clone, Default)]
pub struct ClipboardEvent {
    pub clipboard_data: DataTransfer,
}

#[derive(Debug, Clone, Default)]
pub struct ClipboardItem {
    pub types: Vec<String>,
}

#[derive(Debug, Clone, Default)]
pub struct CloseEvent {
    pub was_clean: bool,
    pub code: u16,
    pub reason: String,
}

#[derive(Debug, Clone, Default)]
pub struct CloseWatcher {
    pub oncancel: EventHandler,
    pub onclose: EventHandler,
}

#[derive(Debug, Clone, Default)]
pub struct ColorPagePopupController {
}

#[derive(Debug, Clone, Default)]
pub struct CommandEvent {
    pub source: Element,
    pub command: String,
}

#[derive(Debug, Clone, Default)]
pub struct Comment {
}

#[derive(Debug, Clone, Default)]
pub struct CompositionEvent {
    pub data: String,
}

#[derive(Debug, Clone, Default)]
pub struct CompressionStream {
    pub readable: ReadableStream,
    pub writable: WritableStream,
}

#[derive(Debug, Clone, Default)]
pub struct ConstantSourceNode {
    pub offset: AudioParam,
}

#[derive(Debug, Clone, Default)]
pub struct ContactAddress {
}

#[derive(Debug, Clone, Default)]
pub struct ContactsManager {
}

#[derive(Debug, Clone, Default)]
pub struct ContainerQueryList {
    pub matches: bool,
}

#[derive(Debug, Clone, Default)]
pub struct ContentIndex {
}

#[derive(Debug, Clone, Default)]
pub struct ContentIndexEvent {
    pub id: String,
}

#[derive(Debug, Clone, Default)]
pub struct ContentVisibilityAutoStateChangeEvent {
    pub skipped: bool,
}

#[derive(Debug, Clone, Default)]
pub struct ConvolverNode {
    pub buffer: AudioBuffer,
    pub normalize: bool,
}

#[derive(Debug, Clone, Default)]
pub struct CookieChangeEvent {
    pub changed: Vec<CookieListItem>,
    pub deleted: Vec<CookieListItem>,
}

#[derive(Debug, Clone, Default)]
pub struct CookieStore {
    pub onchange: EventHandler,
}

#[derive(Debug, Clone, Default)]
pub struct CookieStoreManager {
}

#[derive(Debug, Clone, Default)]
pub struct CoopAccessViolationReportBody {
    pub source_file: String,
    pub line_number: u32,
    pub column_number: u32,
    pub type: String,
    pub property: String,
    pub openee_u_r_l: String,
    pub opener_u_r_l: String,
    pub other_document_u_r_l: String,
}

#[derive(Debug, Clone, Default)]
pub struct CountQueuingStrategy {
    pub high_water_mark: f64,
}

#[derive(Debug, Clone, Default)]
pub struct CrashReportContext {
}

#[derive(Debug, Clone, Default)]
pub struct CreateMonitor {
    pub ondownloadprogress: EventHandler,
}

#[derive(Debug, Clone, Default)]
pub struct Credential {
    pub id: String,
    pub type: String,
}

#[derive(Debug, Clone, Default)]
pub struct CredentialsContainer {
}

#[derive(Debug, Clone, Default)]
pub struct CropTarget {
}

#[derive(Debug, Clone, Default)]
pub struct CrosKiosk {
}

#[derive(Debug, Clone, Default)]
pub struct Crypto {
    pub subtle: SubtleCrypto,
}

#[derive(Debug, Clone, Default)]
pub struct CryptoKey {
    pub type: String,
    pub extractable: bool,
}

#[derive(Debug, Clone, Default)]
pub struct CustomElementRegistry {
}

#[derive(Debug, Clone, Default)]
pub struct CustomEvent {
}

#[derive(Debug, Clone, Default)]
pub struct CustomStateSet {
}

#[derive(Debug, Clone, Default)]
pub struct DOMError {
    pub name: String,
    pub message: String,
}

#[derive(Debug, Clone, Default)]
pub struct DOMException {
    pub code: u16,
    pub name: String,
    pub message: String,
}

#[derive(Debug, Clone, Default)]
pub struct DOMFileSystem {
    pub name: String,
    pub root: DirectoryEntry,
}

#[derive(Debug, Clone, Default)]
pub struct DOMFileSystemSync {
    pub name: String,
    pub root: DirectoryEntrySync,
}

#[derive(Debug, Clone, Default)]
pub struct DOMImplementation {
}

#[derive(Debug, Clone, Default)]
pub struct DOMMatrix {
    pub a: f64,
    pub b: f64,
    pub c: f64,
    pub d: f64,
    pub e: f64,
    pub f: f64,
    pub m11: f64,
    pub m12: f64,
    pub m13: f64,
    pub m14: f64,
    pub m21: f64,
    pub m22: f64,
    pub m23: f64,
    pub m24: f64,
    pub m31: f64,
    pub m32: f64,
    pub m33: f64,
    pub m34: f64,
    pub m41: f64,
    pub m42: f64,
    pub m43: f64,
    pub m44: f64,
}

#[derive(Debug, Clone, Default)]
pub struct DOMMatrixReadOnly {
    pub a: f64,
    pub b: f64,
    pub c: f64,
    pub d: f64,
    pub e: f64,
    pub f: f64,
    pub m11: f64,
    pub m12: f64,
    pub m13: f64,
    pub m14: f64,
    pub m21: f64,
    pub m22: f64,
    pub m23: f64,
    pub m24: f64,
    pub m31: f64,
    pub m32: f64,
    pub m33: f64,
    pub m34: f64,
    pub m41: f64,
    pub m42: f64,
    pub m43: f64,
    pub m44: f64,
    pub is2_d: bool,
    pub is_identity: bool,
}

#[derive(Debug, Clone, Default)]
pub struct DOMParser {
}

#[derive(Debug, Clone, Default)]
pub struct DOMPoint {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub w: f64,
}

#[derive(Debug, Clone, Default)]
pub struct DOMPointReadOnly {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub w: f64,
}

#[derive(Debug, Clone, Default)]
pub struct DOMQuad {
    pub p1: DOMPoint,
    pub p2: DOMPoint,
    pub p3: DOMPoint,
    pub p4: DOMPoint,
}

#[derive(Debug, Clone, Default)]
pub struct DOMRect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

#[derive(Debug, Clone, Default)]
pub struct DOMRectList {
    pub length: u32,
}

#[derive(Debug, Clone, Default)]
pub struct DOMRectReadOnly {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    pub top: f64,
    pub right: f64,
    pub bottom: f64,
    pub left: f64,
}

#[derive(Debug, Clone, Default)]
pub struct DOMStringList {
    pub length: u32,
}

#[derive(Debug, Clone, Default)]
pub struct DOMStringMap {
}

#[derive(Debug, Clone, Default)]
pub struct DOMTokenList {
    pub length: u32,
    pub value: String,
}

#[derive(Debug, Clone, Default)]
pub struct DataTransfer {
    pub drop_effect: String,
    pub effect_allowed: String,
    pub items: DataTransferItemList,
    pub types: Vec<String>,
    pub files: FileList,
}

#[derive(Debug, Clone, Default)]
pub struct DataTransferItem {
    pub kind: String,
    pub type: String,
}

#[derive(Debug, Clone, Default)]
pub struct DataTransferItemList {
    pub length: u32,
}

#[derive(Debug, Clone, Default)]
pub struct DecompressionStream {
    pub readable: ReadableStream,
    pub writable: WritableStream,
}

#[derive(Debug, Clone, Default)]
pub struct DedicatedWorkerGlobalScope {
    pub name: String,
    pub onmessage: EventHandler,
    pub onmessageerror: EventHandler,
    pub onrtctransform: EventHandler,
}

#[derive(Debug, Clone, Default)]
pub struct DelayNode {
    pub delay_time: AudioParam,
}

#[derive(Debug, Clone, Default)]
pub struct DelegatedInkTrailPresenter {
    pub presentation_area: Element,
}

#[derive(Debug, Clone, Default)]
pub struct DeprecatedStorageQuota {
}

#[derive(Debug, Clone, Default)]
pub struct DeprecationReportBody {
    pub id: String,
    pub message: String,
    pub source_file: String,
    pub line_number: u32,
    pub column_number: u32,
}

#[derive(Debug, Clone, Default)]
pub struct DevToolsHost {
}

#[derive(Debug, Clone, Default)]
pub struct DeviceMotionEvent {
    pub acceleration: DeviceMotionEventAcceleration,
    pub acceleration_including_gravity: DeviceMotionEventAcceleration,
    pub rotation_rate: DeviceMotionEventRotationRate,
    pub interval: f64,
}

#[derive(Debug, Clone, Default)]
pub struct DeviceMotionEventAcceleration {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

#[derive(Debug, Clone, Default)]
pub struct DeviceMotionEventRotationRate {
    pub alpha: f64,
    pub beta: f64,
    pub gamma: f64,
}

#[derive(Debug, Clone, Default)]
pub struct DeviceOrientationEvent {
    pub alpha: f64,
    pub beta: f64,
    pub gamma: f64,
    pub absolute: bool,
}

#[derive(Debug, Clone, Default)]
pub struct DevicePosture {
    pub type: DevicePostureType,
    pub onchange: EventHandler,
}

#[derive(Debug, Clone, Default)]
pub struct DictionaryTest {
}

#[derive(Debug, Clone, Default)]
pub struct DigitalCredential {
    pub protocol: String,
}

#[derive(Debug, Clone, Default)]
pub struct DigitalGoodsService {
}

#[derive(Debug, Clone, Default)]
pub struct Directive {
    pub type: DirectiveType,
}

#[derive(Debug, Clone, Default)]
pub struct DirectoryEntry {
}

#[derive(Debug, Clone, Default)]
pub struct DirectoryEntrySync {
}

#[derive(Debug, Clone, Default)]
pub struct DirectoryReader {
}

#[derive(Debug, Clone, Default)]
pub struct DirectoryReaderSync {
}

#[derive(Debug, Clone, Default)]
pub struct Document {
    pub timeline: DocumentTimeline,
    pub implementation: DOMImplementation,
    pub u_r_l: String,
    pub document_u_r_i: String,
    pub compat_mode: String,
    pub character_set: String,
    pub charset: String,
    pub input_encoding: String,
    pub content_type: String,
    pub doctype: DocumentType,
    pub document_element: Element,
    pub xml_encoding: String,
    pub xml_version: String,
    pub xml_standalone: bool,
    pub location: Location,
    pub domain: String,
    pub referrer: String,
    pub cookie: String,
    pub last_modified: String,
    pub ready_state: DocumentReadyState,
    pub title: String,
    pub dir: String,
    pub body: HTMLElement,
    pub head: HTMLHeadElement,
    pub images: HTMLCollection,
    pub embeds: HTMLCollection,
    pub plugins: HTMLCollection,
    pub links: HTMLCollection,
    pub forms: HTMLCollection,
    pub scripts: HTMLCollection,
    pub current_script: HTMLOrSVGScriptElement,
    pub default_view: Window,
    pub design_mode: String,
    pub onreadystatechange: EventHandler,
    pub anchors: HTMLCollection,
    pub applets: HTMLCollection,
    pub fg_color: String,
    pub link_color: String,
    pub vlink_color: String,
    pub alink_color: String,
    pub bg_color: String,
    pub all: HTMLAllCollection,
    pub scrolling_element: Element,
    pub onpointerlockchange: EventHandler,
    pub onpointerlockerror: EventHandler,
    pub hidden: bool,
    pub visibility_state: VisibilityState,
    pub was_discarded: bool,
    pub prerendering: bool,
    pub fragment_directive: FragmentDirective,
    pub feature_policy: FeaturePolicy,
    pub webkit_visibility_state: String,
    pub webkit_hidden: bool,
    pub route_map: RouteMap,
    pub onautofill: EventHandler,
    pub onbeforecopy: EventHandler,
    pub onbeforecut: EventHandler,
    pub onbeforepaste: EventHandler,
    pub onfreeze: EventHandler,
    pub onprerenderingchange: EventHandler,
    pub onresume: EventHandler,
    pub onsearch: EventHandler,
    pub onvisibilitychange: EventHandler,
    pub fullscreen_enabled: bool,
    pub fullscreen: bool,
    pub onfullscreenchange: EventHandler,
    pub onfullscreenerror: EventHandler,
    pub webkit_is_full_screen: bool,
    pub webkit_current_full_screen_element: Element,
    pub webkit_fullscreen_enabled: bool,
    pub webkit_fullscreen_element: Element,
    pub onwebkitfullscreenchange: EventHandler,
    pub onwebkitfullscreenerror: EventHandler,
    pub root_element: SVGSVGElement,
    pub active_view_transition: ViewTransition,
    pub picture_in_picture_enabled: bool,
    pub onabort: EventHandler,
    pub onbeforefilter: EventHandler,
    pub onbeforeinput: EventHandler,
    pub onbeforematch: EventHandler,
    pub onbeforetoggle: EventHandler,
    pub onblur: EventHandler,
    pub oncancel: EventHandler,
    pub oncanplay: EventHandler,
    pub oncanplaythrough: EventHandler,
    pub onchange: EventHandler,
    pub onclick: EventHandler,
    pub onclose: EventHandler,
    pub oncommand: EventHandler,
    pub oncomplete: EventHandler,
    pub oncontentvisibilityautostatechange: EventHandler,
    pub oncontextlost: EventHandler,
    pub oncontextmenu: EventHandler,
    pub oncontextrestored: EventHandler,
    pub oncuechange: EventHandler,
    pub ondblclick: EventHandler,
    pub ondrag: EventHandler,
    pub ondragend: EventHandler,
    pub ondragenter: EventHandler,
    pub ondragleave: EventHandler,
    pub ondragover: EventHandler,
    pub ondragstart: EventHandler,
    pub ondrop: EventHandler,
    pub ondurationchange: EventHandler,
    pub onemptied: EventHandler,
    pub onended: EventHandler,
    pub onerror: OnErrorEventHandler,
    pub onfocus: EventHandler,
    pub onformdata: EventHandler,
    pub oninput: EventHandler,
    pub oninvalid: EventHandler,
    pub onkeydown: EventHandler,
    pub onkeypress: EventHandler,
    pub onkeyup: EventHandler,
    pub onload: EventHandler,
    pub onloadeddata: EventHandler,
    pub onloadedmetadata: EventHandler,
    pub onloadstart: EventHandler,
    pub onmousedown: EventHandler,
    pub onmouseenter: EventHandler,
    pub onmouseleave: EventHandler,
    pub onmousemove: EventHandler,
    pub onmouseout: EventHandler,
    pub onmouseover: EventHandler,
    pub onmouseup: EventHandler,
    pub onmousewheel: EventHandler,
    pub onoverscrollcancel: EventHandler,
    pub onoverscrollchanging: EventHandler,
    pub onoverscrollend: EventHandler,
    pub onoverscrollstart: EventHandler,
    pub onpause: EventHandler,
    pub onplay: EventHandler,
    pub onplaying: EventHandler,
    pub onprogress: EventHandler,
    pub onratechange: EventHandler,
    pub onreset: EventHandler,
    pub onresize: EventHandler,
    pub onscroll: EventHandler,
    pub onscrollend: EventHandler,
    pub onsecuritypolicyviolation: EventHandler,
    pub onseeked: EventHandler,
    pub onseeking: EventHandler,
    pub onselect: EventHandler,
    pub onslotchange: EventHandler,
    pub onscrollsnapchange: EventHandler,
    pub onscrollsnapchanging: EventHandler,
    pub onstalled: EventHandler,
    pub onsubmit: EventHandler,
    pub onsuspend: EventHandler,
    pub ontimeupdate: EventHandler,
    pub ontoggle: EventHandler,
    pub onvolumechange: EventHandler,
    pub onwaiting: EventHandler,
    pub onwebkitanimationend: EventHandler,
    pub onwebkitanimationiteration: EventHandler,
    pub onwebkitanimationstart: EventHandler,
    pub onwebkittransitionend: EventHandler,
    pub onwheel: EventHandler,
    pub onauxclick: EventHandler,
    pub ongotpointercapture: EventHandler,
    pub onlostpointercapture: EventHandler,
    pub onpointerdown: EventHandler,
    pub onpointermove: EventHandler,
    pub onpointerrawupdate: EventHandler,
    pub onpointerup: EventHandler,
    pub onpointercancel: EventHandler,
    pub onpointerover: EventHandler,
    pub onpointerout: EventHandler,
    pub onpointerenter: EventHandler,
    pub onpointerleave: EventHandler,
    pub ontouchcancel: EventHandler,
    pub ontouchend: EventHandler,
    pub ontouchmove: EventHandler,
    pub ontouchstart: EventHandler,
    pub onselectstart: EventHandler,
    pub onselectionchange: EventHandler,
    pub onanimationcancel: EventHandler,
    pub onanimationend: EventHandler,
    pub onanimationiteration: EventHandler,
    pub onanimationstart: EventHandler,
    pub ontransitionrun: EventHandler,
    pub ontransitionstart: EventHandler,
    pub ontransitionend: EventHandler,
    pub ontransitioncancel: EventHandler,
    pub onbeforexrselect: EventHandler,
    pub oncopy: EventHandler,
    pub oncut: EventHandler,
    pub onpaste: EventHandler,
    pub children: HTMLCollection,
    pub first_element_child: Element,
    pub last_element_child: Element,
    pub child_element_count: u32,
    pub active_element: Element,
    pub style_sheets: StyleSheetList,
    pub pointer_lock_element: Element,
    pub fullscreen_element: Element,
    pub picture_in_picture_element: Element,
    pub custom_element_registry: CustomElementRegistry,
    pub fonts: FontFaceSet,
}

#[derive(Debug, Clone, Default)]
pub struct DocumentFragment {
    pub children: HTMLCollection,
    pub first_element_child: Element,
    pub last_element_child: Element,
    pub child_element_count: u32,
}

#[derive(Debug, Clone, Default)]
pub struct DocumentPictureInPicture {
    pub window: Window,
    pub onenter: EventHandler,
}

#[derive(Debug, Clone, Default)]
pub struct DocumentPictureInPictureEvent {
    pub window: Window,
}

#[derive(Debug, Clone, Default)]
pub struct DocumentPolicyViolationReportBody {
    pub feature_id: String,
    pub source_file: String,
    pub line_number: u32,
    pub column_number: u32,
    pub disposition: String,
    pub message: String,
}

#[derive(Debug, Clone, Default)]
pub struct DocumentTimeline {
}

#[derive(Debug, Clone, Default)]
pub struct DocumentType {
    pub name: String,
    pub public_id: String,
    pub system_id: String,
}

#[derive(Debug, Clone, Default)]
pub struct DragEvent {
    pub data_transfer: DataTransfer,
}

#[derive(Debug, Clone, Default)]
pub struct DynamicsCompressorNode {
    pub threshold: AudioParam,
    pub knee: AudioParam,
    pub ratio: AudioParam,
    pub reduction: f64,
    pub attack: AudioParam,
    pub release: AudioParam,
}

#[derive(Debug, Clone, Default)]
pub struct EXTBlendMinMax {
}

#[derive(Debug, Clone, Default)]
pub struct EXTClipControl {
}

#[derive(Debug, Clone, Default)]
pub struct EXTColorBufferFloat {
}

#[derive(Debug, Clone, Default)]
pub struct EXTColorBufferHalfFloat {
}

#[derive(Debug, Clone, Default)]
pub struct EXTConservativeDepth {
}

#[derive(Debug, Clone, Default)]
pub struct EXTDepthClamp {
}

#[derive(Debug, Clone, Default)]
pub struct EXTDisjointTimerQuery {
}

#[derive(Debug, Clone, Default)]
pub struct EXTDisjointTimerQueryWebGL2 {
}

#[derive(Debug, Clone, Default)]
pub struct EXTFloatBlend {
}

#[derive(Debug, Clone, Default)]
pub struct EXTFragDepth {
}

#[derive(Debug, Clone, Default)]
pub struct EXTPolygonOffsetClamp {
}

#[derive(Debug, Clone, Default)]
pub struct EXTRenderSnorm {
}

#[derive(Debug, Clone, Default)]
pub struct EXTShaderTextureLOD {
}

#[derive(Debug, Clone, Default)]
pub struct EXTTextureCompressionBPTC {
}

#[derive(Debug, Clone, Default)]
pub struct EXTTextureCompressionRGTC {
}

#[derive(Debug, Clone, Default)]
pub struct EXTTextureFilterAnisotropic {
}

#[derive(Debug, Clone, Default)]
pub struct EXTTextureMirrorClampToEdge {
}

#[derive(Debug, Clone, Default)]
pub struct EXTTextureNorm16 {
}

#[derive(Debug, Clone, Default)]
pub struct EXTsRGB {
}

#[derive(Debug, Clone, Default)]
pub struct EditContext {
    pub text: String,
    pub selection_start: u32,
    pub selection_end: u32,
    pub character_bounds_range_start: u32,
    pub ontextupdate: EventHandler,
    pub ontextformatupdate: EventHandler,
    pub oncharacterboundsupdate: EventHandler,
    pub oncompositionstart: EventHandler,
    pub oncompositionend: EventHandler,
}

#[derive(Debug, Clone, Default)]
pub struct Element {
    pub namespace_u_r_i: String,
    pub prefix: String,
    pub local_name: String,
    pub tag_name: String,
    pub id: String,
    pub class_name: String,
    pub class_list: DOMTokenList,
    pub slot: String,
    pub attributes: NamedNodeMap,
    pub shadow_root: ShadowRoot,
    pub part: DOMTokenList,
    pub assigned_slot: HTMLSlotElement,
    pub scroll_top: f64,
    pub scroll_left: f64,
    pub scroll_width: i32,
    pub scroll_height: i32,
    pub client_top: i32,
    pub client_left: i32,
    pub client_width: i32,
    pub client_height: i32,
    pub current_c_s_s_zoom: f64,
    pub computed_role: String,
    pub computed_name: String,
    pub onbeforecopy: EventHandler,
    pub onbeforecut: EventHandler,
    pub onbeforepaste: EventHandler,
    pub onsearch: EventHandler,
    pub element_timing: String,
    pub container_timing: String,
    pub container_timing_ignore: bool,
    pub heading_offset: u32,
    pub heading_reset: bool,
    pub custom_element_registry: CustomElementRegistry,
    pub onfullscreenchange: EventHandler,
    pub onfullscreenerror: EventHandler,
    pub onwebkitfullscreenchange: EventHandler,
    pub onwebkitfullscreenerror: EventHandler,
    pub active_view_transition: ViewTransition,
    pub role: String,
    pub aria_atomic: String,
    pub aria_auto_complete: String,
    pub aria_busy: String,
    pub aria_braille_label: String,
    pub aria_braille_role_description: String,
    pub aria_checked: String,
    pub aria_col_count: String,
    pub aria_col_index: String,
    pub aria_col_index_text: String,
    pub aria_col_span: String,
    pub aria_current: String,
    pub aria_description: String,
    pub aria_disabled: String,
    pub aria_expanded: String,
    pub aria_has_popup: String,
    pub aria_hidden: String,
    pub aria_invalid: String,
    pub aria_key_shortcuts: String,
    pub aria_label: String,
    pub aria_level: String,
    pub aria_live: String,
    pub aria_modal: String,
    pub aria_multi_line: String,
    pub aria_multi_selectable: String,
    pub aria_orientation: String,
    pub aria_placeholder: String,
    pub aria_pos_in_set: String,
    pub aria_pressed: String,
    pub aria_read_only: String,
    pub aria_relevant: String,
    pub aria_required: String,
    pub aria_role_description: String,
    pub aria_row_count: String,
    pub aria_row_index: String,
    pub aria_row_index_text: String,
    pub aria_row_span: String,
    pub aria_selected: String,
    pub aria_set_size: String,
    pub aria_sort: String,
    pub aria_value_max: String,
    pub aria_value_min: String,
    pub aria_value_now: String,
    pub aria_value_text: String,
    pub aria_virtual_content: String,
    pub aria_active_descendant_element: Element,
    pub aria_controls_elements: Vec<Element>,
    pub aria_described_by_elements: Vec<Element>,
    pub aria_details_elements: Vec<Element>,
    pub aria_error_message_elements: Vec<Element>,
    pub aria_flow_to_elements: Vec<Element>,
    pub aria_labelled_by_elements: Vec<Element>,
    pub aria_owns_elements: Vec<Element>,
    pub children: HTMLCollection,
    pub first_element_child: Element,
    pub last_element_child: Element,
    pub child_element_count: u32,
    pub previous_element_sibling: Element,
    pub next_element_sibling: Element,
}

#[derive(Debug, Clone, Default)]
pub struct ElementBehavior {
}

#[derive(Debug, Clone, Default)]
pub struct ElementImage {
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, Clone, Default)]
pub struct ElementInternals {
    pub form: HTMLElement,
    pub will_validate: bool,
    pub validity: ValidityState,
    pub validation_message: String,
    pub labels: NodeList,
    pub states: CustomStateSet,
    pub shadow_root: ShadowRoot,
    pub behaviors: Vec<ElementBehavior>,
    pub role: String,
    pub aria_atomic: String,
    pub aria_auto_complete: String,
    pub aria_busy: String,
    pub aria_braille_label: String,
    pub aria_braille_role_description: String,
    pub aria_checked: String,
    pub aria_col_count: String,
    pub aria_col_index: String,
    pub aria_col_index_text: String,
    pub aria_col_span: String,
    pub aria_current: String,
    pub aria_description: String,
    pub aria_disabled: String,
    pub aria_expanded: String,
    pub aria_has_popup: String,
    pub aria_hidden: String,
    pub aria_invalid: String,
    pub aria_key_shortcuts: String,
    pub aria_label: String,
    pub aria_level: String,
    pub aria_live: String,
    pub aria_modal: String,
    pub aria_multi_line: String,
    pub aria_multi_selectable: String,
    pub aria_orientation: String,
    pub aria_placeholder: String,
    pub aria_pos_in_set: String,
    pub aria_pressed: String,
    pub aria_read_only: String,
    pub aria_relevant: String,
    pub aria_required: String,
    pub aria_role_description: String,
    pub aria_row_count: String,
    pub aria_row_index: String,
    pub aria_row_index_text: String,
    pub aria_row_span: String,
    pub aria_selected: String,
    pub aria_set_size: String,
    pub aria_sort: String,
    pub aria_value_max: String,
    pub aria_value_min: String,
    pub aria_value_now: String,
    pub aria_value_text: String,
    pub aria_virtual_content: String,
    pub aria_active_descendant_element: Element,
    pub aria_controls_elements: Vec<Element>,
    pub aria_described_by_elements: Vec<Element>,
    pub aria_details_elements: Vec<Element>,
    pub aria_error_message_elements: Vec<Element>,
    pub aria_flow_to_elements: Vec<Element>,
    pub aria_labelled_by_elements: Vec<Element>,
    pub aria_owns_elements: Vec<Element>,
}

#[derive(Debug, Clone, Default)]
pub struct EmailVerifiedEvent {
    pub presentation_token: String,
}

#[derive(Debug, Clone, Default)]
pub struct EncodedAudioChunk {
    pub type: EncodedAudioChunkType,
    pub timestamp: i64,
    pub byte_length: u32,
    pub duration: u64,
}

#[derive(Debug, Clone, Default)]
pub struct EncodedVideoChunk {
    pub type: EncodedVideoChunkType,
    pub timestamp: i64,
    pub duration: u64,
    pub byte_length: u32,
}

#[derive(Debug, Clone, Default)]
pub struct Entry {
    pub is_file: bool,
    pub is_directory: bool,
    pub name: String,
    pub full_path: String,
    pub filesystem: DOMFileSystem,
}

#[derive(Debug, Clone, Default)]
pub struct EntrySync {
    pub is_file: bool,
    pub is_directory: bool,
    pub name: String,
    pub full_path: String,
    pub filesystem: DOMFileSystemSync,
}

#[derive(Debug, Clone, Default)]
pub struct ErrorEvent {
    pub message: String,
    pub filename: String,
    pub lineno: u32,
    pub colno: u32,
}

#[derive(Debug, Clone, Default)]
pub struct Event {
    pub type: String,
    pub target: EventTarget,
    pub current_target: EventTarget,
    pub event_phase: u16,
    pub bubbles: bool,
    pub cancelable: bool,
    pub default_prevented: bool,
    pub composed: bool,
    pub is_trusted: bool,
    pub time_stamp: DOMHighResTimeStamp,
    pub src_element: EventTarget,
    pub return_value: bool,
    pub cancel_bubble: bool,
}

#[derive(Debug, Clone, Default)]
pub struct EventCounts {
}

#[derive(Debug, Clone, Default)]
pub struct EventSource {
    pub url: String,
    pub with_credentials: bool,
    pub ready_state: u16,
    pub onopen: EventHandler,
    pub onmessage: EventHandler,
    pub onerror: EventHandler,
}

#[derive(Debug, Clone, Default)]
pub struct EventTarget {
}

#[derive(Debug, Clone, Default)]
pub struct EventTrigger {
    pub event_type: String,
    pub event_target: EventTarget,
}

#[derive(Debug, Clone, Default)]
pub struct ExtendableCookieChangeEvent {
    pub changed: Vec<CookieListItem>,
    pub deleted: Vec<CookieListItem>,
}

#[derive(Debug, Clone, Default)]
pub struct ExtendableEvent {
}

#[derive(Debug, Clone, Default)]
pub struct ExtendableMessageEvent {
    pub origin: String,
    pub last_event_id: String,
    pub ports: Vec<MessagePort>,
}

#[derive(Debug, Clone, Default)]
pub struct External {
}

#[derive(Debug, Clone, Default)]
pub struct EyeDropper {
}

#[derive(Debug, Clone, Default)]
pub struct FaceDetector {
}

#[derive(Debug, Clone, Default)]
pub struct FeaturePolicy {
}

#[derive(Debug, Clone, Default)]
pub struct FederatedCredential {
    pub provider: String,
    pub protocol: String,
    pub name: String,
    pub icon_u_r_l: String,
}

#[derive(Debug, Clone, Default)]
pub struct Fence {
}

#[derive(Debug, Clone, Default)]
pub struct FencedFrameConfig {
}

#[derive(Debug, Clone, Default)]
pub struct FetchEvent {
    pub request: Request,
    pub client_id: String,
    pub resulting_client_id: String,
    pub is_reload: bool,
}

#[derive(Debug, Clone, Default)]
pub struct FetchLaterResult {
    pub activated: bool,
}

#[derive(Debug, Clone, Default)]
pub struct File {
    pub name: String,
    pub last_modified: i64,
    pub webkit_relative_path: String,
}

#[derive(Debug, Clone, Default)]
pub struct FileEntry {
}

#[derive(Debug, Clone, Default)]
pub struct FileEntrySync {
}

#[derive(Debug, Clone, Default)]
pub struct FileList {
    pub length: u32,
}

#[derive(Debug, Clone, Default)]
pub struct FileReader {
    pub ready_state: u16,
    pub error: DOMException,
    pub onloadstart: EventHandler,
    pub onprogress: EventHandler,
    pub onload: EventHandler,
    pub onabort: EventHandler,
    pub onerror: EventHandler,
    pub onloadend: EventHandler,
}

#[derive(Debug, Clone, Default)]
pub struct FileReaderSync {
}

#[derive(Debug, Clone, Default)]
pub struct FileSystemDirectoryHandle {
}

#[derive(Debug, Clone, Default)]
pub struct FileSystemFileHandle {
}

#[derive(Debug, Clone, Default)]
pub struct FileSystemHandle {
    pub kind: FileSystemHandleKind,
    pub name: String,
}

#[derive(Debug, Clone, Default)]
pub struct FileSystemObserver {
}

#[derive(Debug, Clone, Default)]
pub struct FileSystemSyncAccessHandle {
    pub mode: String,
}

#[derive(Debug, Clone, Default)]
pub struct FileSystemWritableFileStream {
    pub mode: String,
}

#[derive(Debug, Clone, Default)]
pub struct FileWriter {
    pub ready_state: u16,
    pub error: DOMException,
    pub position: i64,
    pub length: i64,
    pub onwritestart: EventHandler,
    pub onprogress: EventHandler,
    pub onwrite: EventHandler,
    pub onabort: EventHandler,
    pub onerror: EventHandler,
    pub onwriteend: EventHandler,
}

#[derive(Debug, Clone, Default)]
pub struct FileWriterSync {
    pub position: i64,
    pub length: i64,
}

#[derive(Debug, Clone, Default)]
pub struct FocusEvent {
    pub related_target: EventTarget,
}

#[derive(Debug, Clone, Default)]
pub struct FontData {
    pub postscript_name: String,
    pub full_name: String,
    pub family: String,
    pub style: String,
}

#[derive(Debug, Clone, Default)]
pub struct FontFace {
    pub family: CSSOMString,
    pub style: CSSOMString,
    pub weight: CSSOMString,
    pub stretch: CSSOMString,
    pub unicode_range: CSSOMString,
    pub variant: CSSOMString,
    pub feature_settings: CSSOMString,
    pub variation_settings: CSSOMString,
    pub display: CSSOMString,
    pub ascent_override: CSSOMString,
    pub descent_override: CSSOMString,
    pub line_gap_override: CSSOMString,
    pub size_adjust: CSSOMString,
    pub status: FontFaceLoadStatus,
}

#[derive(Debug, Clone, Default)]
pub struct FontFaceSet {
    pub onloading: EventHandler,
    pub onloadingdone: EventHandler,
    pub onloadingerror: EventHandler,
    pub status: FontFaceSetLoadStatus,
}

#[derive(Debug, Clone, Default)]
pub struct FontFaceSetLoadEvent {
    pub fontfaces: Vec<FontFace>,
}

#[derive(Debug, Clone, Default)]
pub struct FormData {
}

#[derive(Debug, Clone, Default)]
pub struct FormDataEvent {
    pub form_data: FormData,
}

#[derive(Debug, Clone, Default)]
pub struct FragmentDirective {
    pub items: Vec<Directive>,
}

#[derive(Debug, Clone, Default)]
pub struct GCObservation {
    pub was_collected: bool,
}

#[derive(Debug, Clone, Default)]
pub struct GPU {
    pub wgsl_language_features: WGSLLanguageFeatures,
}

#[derive(Debug, Clone, Default)]
pub struct GPUAdapter {
    pub features: GPUSupportedFeatures,
    pub limits: GPUSupportedLimits,
    pub info: GPUAdapterInfo,
}

#[derive(Debug, Clone, Default)]
pub struct GPUAdapterInfo {
    pub vendor: String,
    pub architecture: String,
    pub device: String,
    pub description: String,
    pub subgroup_min_size: u32,
    pub subgroup_max_size: u32,
    pub is_fallback_adapter: bool,
    pub driver: String,
    pub backend: String,
    pub type: String,
    pub memory_heaps: Vec<GPUMemoryHeapInfo>,
    pub d3d_shader_model: u32,
    pub vk_driver_version: u32,
    pub power_preference: String,
    pub subgroup_matrix_configs: Vec<GPUSubgroupMatrixConfig>,
}

#[derive(Debug, Clone, Default)]
pub struct GPUBindGroup {
    pub label: String,
}

#[derive(Debug, Clone, Default)]
pub struct GPUBindGroupLayout {
    pub label: String,
}

#[derive(Debug, Clone, Default)]
pub struct GPUBuffer {
    pub size: GPUSize64Out,
    pub usage: GPUFlagsConstant,
    pub map_state: GPUBufferMapState,
    pub label: String,
}

#[derive(Debug, Clone, Default)]
pub struct GPUCanvasContext {
}

#[derive(Debug, Clone, Default)]
pub struct GPUCommandBuffer {
    pub label: String,
}

#[derive(Debug, Clone, Default)]
pub struct GPUCommandEncoder {
    pub label: String,
}

#[derive(Debug, Clone, Default)]
pub struct GPUCompilationInfo {
    pub messages: Vec<GPUCompilationMessage>,
}

#[derive(Debug, Clone, Default)]
pub struct GPUCompilationMessage {
    pub message: String,
    pub type: GPUCompilationMessageType,
    pub line_num: u64,
    pub line_pos: u64,
    pub offset: u64,
    pub length: u64,
}

#[derive(Debug, Clone, Default)]
pub struct GPUComputePassEncoder {
    pub label: String,
}

#[derive(Debug, Clone, Default)]
pub struct GPUComputePipeline {
    pub label: String,
}

#[derive(Debug, Clone, Default)]
pub struct GPUDevice {
    pub features: GPUSupportedFeatures,
    pub limits: GPUSupportedLimits,
    pub adapter_info: GPUAdapterInfo,
    pub queue: GPUQueue,
    pub onuncapturederror: EventHandler,
    pub label: String,
}

#[derive(Debug, Clone, Default)]
pub struct GPUDeviceLostInfo {
    pub reason: GPUDeviceLostReason,
    pub message: String,
}

#[derive(Debug, Clone, Default)]
pub struct GPUError {
    pub message: String,
}

#[derive(Debug, Clone, Default)]
pub struct GPUExternalTexture {
    pub is_zero_copy: bool,
    pub label: String,
}

#[derive(Debug, Clone, Default)]
pub struct GPUInternalError {
}

#[derive(Debug, Clone, Default)]
pub struct GPUMemoryHeapInfo {
    pub size: u64,
    pub properties: GPUHeapPropertyFlags,
}

#[derive(Debug, Clone, Default)]
pub struct GPUOutOfMemoryError {
}

#[derive(Debug, Clone, Default)]
pub struct GPUPipelineError {
    pub reason: GPUPipelineErrorReason,
}

#[derive(Debug, Clone, Default)]
pub struct GPUPipelineLayout {
    pub label: String,
}

#[derive(Debug, Clone, Default)]
pub struct GPUQuerySet {
    pub type: GPUQueryType,
    pub count: GPUSize32,
    pub label: String,
}

#[derive(Debug, Clone, Default)]
pub struct GPUQueue {
    pub label: String,
}

#[derive(Debug, Clone, Default)]
pub struct GPURenderBundle {
    pub label: String,
}

#[derive(Debug, Clone, Default)]
pub struct GPURenderBundleEncoder {
    pub label: String,
}

#[derive(Debug, Clone, Default)]
pub struct GPURenderPassEncoder {
    pub label: String,
}

#[derive(Debug, Clone, Default)]
pub struct GPURenderPipeline {
    pub label: String,
}

#[derive(Debug, Clone, Default)]
pub struct GPUSampler {
    pub label: String,
}

#[derive(Debug, Clone, Default)]
pub struct GPUShaderModule {
    pub label: String,
}

#[derive(Debug, Clone, Default)]
pub struct GPUSubgroupMatrixConfig {
    pub component_type: GPUSubgroupMatrixComponentType,
    pub result_component_type: GPUSubgroupMatrixComponentType,
    pub m: u64,
    pub n: u64,
    pub k: u64,
}

#[derive(Debug, Clone, Default)]
pub struct GPUSupportedFeatures {
}

#[derive(Debug, Clone, Default)]
pub struct GPUSupportedLimits {
    pub max_texture_dimension1_d: u32,
    pub max_texture_dimension2_d: u32,
    pub max_texture_dimension3_d: u32,
    pub max_texture_array_layers: u32,
    pub max_bind_groups: u32,
    pub max_bind_groups_plus_vertex_buffers: u32,
    pub max_bindings_per_bind_group: u32,
    pub max_dynamic_uniform_buffers_per_pipeline_layout: u32,
    pub max_dynamic_storage_buffers_per_pipeline_layout: u32,
    pub max_sampled_textures_per_shader_stage: u32,
    pub max_samplers_per_shader_stage: u32,
    pub max_storage_buffers_per_shader_stage: u32,
    pub max_storage_textures_per_shader_stage: u32,
    pub max_uniform_buffers_per_shader_stage: u32,
    pub max_uniform_buffer_binding_size: u64,
    pub max_storage_buffer_binding_size: u64,
    pub min_uniform_buffer_offset_alignment: u32,
    pub min_storage_buffer_offset_alignment: u32,
    pub max_vertex_buffers: u32,
    pub max_buffer_size: u64,
    pub max_vertex_attributes: u32,
    pub max_vertex_buffer_array_stride: u32,
    pub max_inter_stage_shader_variables: u32,
    pub max_color_attachments: u32,
    pub max_color_attachment_bytes_per_sample: u32,
    pub max_compute_workgroup_storage_size: u32,
    pub max_compute_invocations_per_workgroup: u32,
    pub max_compute_workgroup_size_x: u32,
    pub max_compute_workgroup_size_y: u32,
    pub max_compute_workgroup_size_z: u32,
    pub max_compute_workgroups_per_dimension: u32,
    pub max_immediate_size: u32,
    pub max_storage_buffers_in_fragment_stage: u32,
    pub max_storage_textures_in_fragment_stage: u32,
    pub max_storage_buffers_in_vertex_stage: u32,
    pub max_storage_textures_in_vertex_stage: u32,
}

#[derive(Debug, Clone, Default)]
pub struct GPUTexture {
    pub width: GPUIntegerCoordinate,
    pub height: GPUIntegerCoordinate,
    pub depth_or_array_layers: GPUIntegerCoordinate,
    pub mip_level_count: GPUIntegerCoordinate,
    pub sample_count: GPUSize32,
    pub dimension: GPUTextureDimension,
    pub format: GPUTextureFormat,
    pub usage: GPUFlagsConstant,
    pub label: String,
}

#[derive(Debug, Clone, Default)]
pub struct GPUTextureView {
    pub label: String,
}

#[derive(Debug, Clone, Default)]
pub struct GPUUncapturedErrorEvent {
    pub error: GPUError,
}

#[derive(Debug, Clone, Default)]
pub struct GPUValidationError {
}

#[derive(Debug, Clone, Default)]
pub struct GainNode {
    pub gain: AudioParam,
}

#[derive(Debug, Clone, Default)]
pub struct Gamepad {
    pub id: String,
    pub index: i32,
    pub connected: bool,
    pub timestamp: DOMHighResTimeStamp,
    pub mapping: GamepadMappingType,
    pub axes: Vec<f64>,
    pub buttons: Vec<GamepadButton>,
    pub vibration_actuator: GamepadHapticActuator,
    pub touch_events: Vec<GamepadTouch>,
}

#[derive(Debug, Clone, Default)]
pub struct GamepadButton {
    pub pressed: bool,
    pub touched: bool,
    pub value: f64,
}

#[derive(Debug, Clone, Default)]
pub struct GamepadEvent {
    pub gamepad: Gamepad,
}

#[derive(Debug, Clone, Default)]
pub struct GamepadHapticActuator {
    pub effects: Vec<GamepadHapticEffectType>,
    pub type: GamepadHapticActuatorType,
}

#[derive(Debug, Clone, Default)]
pub struct GamepadRawInputChangeEvent {
    pub axes_changed: Vec<i32>,
    pub buttons_value_changed: Vec<i32>,
    pub buttons_pressed: Vec<i32>,
    pub buttons_released: Vec<i32>,
    pub touches_changed: Vec<i32>,
}

#[derive(Debug, Clone, Default)]
pub struct GamepadTouch {
    pub touch_id: u32,
}

#[derive(Debug, Clone, Default)]
pub struct GarbageCollectedScriptWrappable {
}

#[derive(Debug, Clone, Default)]
pub struct Geolocation {
}

#[derive(Debug, Clone, Default)]
pub struct GeolocationCoordinates {
    pub latitude: f64,
    pub longitude: f64,
    pub altitude: f64,
    pub accuracy: f64,
    pub altitude_accuracy: f64,
    pub heading: f64,
    pub speed: f64,
}

#[derive(Debug, Clone, Default)]
pub struct GeolocationPermissionStatus {
    pub accuracy_mode: AccuracyMode,
}

#[derive(Debug, Clone, Default)]
pub struct GeolocationPosition {
    pub coords: GeolocationCoordinates,
    pub timestamp: EpochTimeStamp,
}

#[derive(Debug, Clone, Default)]
pub struct GeolocationPositionError {
    pub code: u16,
    pub message: String,
}

#[derive(Debug, Clone, Default)]
pub struct GravitySensor {
}

#[derive(Debug, Clone, Default)]
pub struct Gyroscope {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

#[derive(Debug, Clone, Default)]
pub struct HID {
    pub onconnect: EventHandler,
    pub ondisconnect: EventHandler,
}

#[derive(Debug, Clone, Default)]
pub struct HIDConnectionEvent {
    pub device: HIDDevice,
}

#[derive(Debug, Clone, Default)]
pub struct HIDDevice {
    pub oninputreport: EventHandler,
    pub opened: bool,
    pub vendor_id: u16,
    pub product_id: u16,
    pub product_name: String,
    pub collections: Vec<HIDCollectionInfo>,
}

#[derive(Debug, Clone, Default)]
pub struct HIDInputReportEvent {
    pub device: HIDDevice,
}

#[derive(Debug, Clone, Default)]
pub struct HTMLAllCollection {
    pub length: u32,
}

#[derive(Debug, Clone, Default)]
pub struct HTMLAnchorElement {
    pub target: String,
    pub download: String,
    pub ping: String,
    pub rel: String,
    pub rel_list: DOMTokenList,
    pub hreflang: String,
    pub href_translate: String,
    pub type: String,
    pub referrer_policy: String,
    pub text: String,
    pub coords: String,
    pub charset: String,
    pub name: String,
    pub rev: String,
    pub shape: String,
    pub attribution_src: String,
    pub href: String,
    pub origin: String,
    pub protocol: String,
    pub username: String,
    pub password: String,
    pub host: String,
    pub hostname: String,
    pub port: String,
    pub pathname: String,
    pub search: String,
    pub hash: String,
    pub interest_for_element: Element,
}

#[derive(Debug, Clone, Default)]
pub struct HTMLAreaElement {
    pub alt: String,
    pub coords: String,
    pub download: String,
    pub shape: String,
    pub target: String,
    pub ping: String,
    pub rel: String,
    pub rel_list: DOMTokenList,
    pub referrer_policy: String,
    pub no_href: bool,
    pub attribution_src: String,
    pub href: String,
    pub origin: String,
    pub protocol: String,
    pub username: String,
    pub password: String,
    pub host: String,
    pub hostname: String,
    pub port: String,
    pub pathname: String,
    pub search: String,
    pub hash: String,
    pub interest_for_element: Element,
}

#[derive(Debug, Clone, Default)]
pub struct HTMLAudioElement {
}

#[derive(Debug, Clone, Default)]
pub struct HTMLBRElement {
    pub clear: String,
}

#[derive(Debug, Clone, Default)]
pub struct HTMLBaseElement {
    pub href: String,
    pub target: String,
}

#[derive(Debug, Clone, Default)]
pub struct HTMLBodyElement {
    pub text: String,
    pub link: String,
    pub v_link: String,
    pub a_link: String,
    pub bg_color: String,
    pub background: String,
    pub onblur: EventHandler,
    pub onerror: OnErrorEventHandler,
    pub onfocus: EventHandler,
    pub onload: EventHandler,
    pub onresize: EventHandler,
    pub onscroll: EventHandler,
    pub onorientationchange: EventHandler,
    pub onafterprint: EventHandler,
    pub onbeforeprint: EventHandler,
    pub onbeforeunload: OnBeforeUnloadEventHandler,
    pub onhashchange: EventHandler,
    pub onlanguagechange: EventHandler,
    pub onmessage: EventHandler,
    pub onmessageerror: EventHandler,
    pub onmove: EventHandler,
    pub onoffline: EventHandler,
    pub ononline: EventHandler,
    pub onpagehide: EventHandler,
    pub onpageshow: EventHandler,
    pub onpopstate: EventHandler,
    pub onrejectionhandled: EventHandler,
    pub onstorage: EventHandler,
    pub ontimezonechange: EventHandler,
    pub onunhandledrejection: EventHandler,
    pub onunload: EventHandler,
    pub ongamepadconnected: EventHandler,
    pub ongamepaddisconnected: EventHandler,
    pub ongamepadrawinputchanged: EventHandler,
}

#[derive(Debug, Clone, Default)]
pub struct HTMLButtonElement {
    pub disabled: bool,
    pub form: HTMLElement,
    pub form_action: String,
    pub form_enctype: String,
    pub form_method: String,
    pub form_no_validate: bool,
    pub form_target: String,
    pub name: String,
    pub type: String,
    pub value: String,
    pub will_validate: bool,
    pub validity: ValidityState,
    pub validation_message: String,
    pub labels: NodeList,
    pub popover_target_element: Element,
    pub popover_target_action: String,
    pub command_for_element: Element,
    pub command: String,
    pub interest_for_element: Element,
}

#[derive(Debug, Clone, Default)]
pub struct HTMLCanvasElement {
    pub width: u32,
    pub height: u32,
    pub layout_subtree: bool,
    pub onpaint: EventHandler,
}

#[derive(Debug, Clone, Default)]
pub struct HTMLCollection {
    pub length: u32,
}

#[derive(Debug, Clone, Default)]
pub struct HTMLCredentialElement {
    pub type: String,
    pub client_id: String,
    pub config_u_r_l: String,
    pub login_hint: String,
    pub domain_hint: String,
    pub fields: String,
    pub params: String,
}

#[derive(Debug, Clone, Default)]
pub struct HTMLDListElement {
    pub compact: bool,
}

#[derive(Debug, Clone, Default)]
pub struct HTMLDataElement {
    pub value: String,
}

#[derive(Debug, Clone, Default)]
pub struct HTMLDataListElement {
    pub options: HTMLCollection,
}

#[derive(Debug, Clone, Default)]
pub struct HTMLDetailsElement {
    pub open: bool,
    pub name: String,
}

#[derive(Debug, Clone, Default)]
pub struct HTMLDialogElement {
    pub open: bool,
    pub return_value: String,
    pub closed_by: String,
}

#[derive(Debug, Clone, Default)]
pub struct HTMLDirectoryElement {
    pub compact: bool,
}

#[derive(Debug, Clone, Default)]
pub struct HTMLDivElement {
    pub align: String,
}

#[derive(Debug, Clone, Default)]
pub struct HTMLDocument {
}

#[derive(Debug, Clone, Default)]
pub struct HTMLElement {
    pub title: String,
    pub lang: String,
    pub translate: bool,
    pub dir: String,
    pub inert: bool,
    pub access_key: String,
    pub access_key_label: String,
    pub draggable: bool,
    pub spellcheck: bool,
    pub autocapitalize: String,
    pub edit_context: EditContext,
    pub content_editable: String,
    pub enter_key_hint: String,
    pub is_content_editable: bool,
    pub input_mode: String,
    pub virtual_keyboard_policy: String,
    pub scroll_parent: Element,
    pub offset_parent: Element,
    pub offset_top: i32,
    pub offset_left: i32,
    pub offset_width: i32,
    pub offset_height: i32,
    pub popover: String,
    pub overscrollcontainer: String,
    pub overscrollarea: String,
    pub outer_text: String,
    pub writing_suggestions: String,
    pub onabort: EventHandler,
    pub onbeforefilter: EventHandler,
    pub onbeforeinput: EventHandler,
    pub onbeforematch: EventHandler,
    pub onbeforetoggle: EventHandler,
    pub onblur: EventHandler,
    pub oncancel: EventHandler,
    pub oncanplay: EventHandler,
    pub oncanplaythrough: EventHandler,
    pub onchange: EventHandler,
    pub onclick: EventHandler,
    pub onclose: EventHandler,
    pub oncommand: EventHandler,
    pub oncomplete: EventHandler,
    pub oncontentvisibilityautostatechange: EventHandler,
    pub oncontextlost: EventHandler,
    pub oncontextmenu: EventHandler,
    pub oncontextrestored: EventHandler,
    pub oncuechange: EventHandler,
    pub ondblclick: EventHandler,
    pub ondrag: EventHandler,
    pub ondragend: EventHandler,
    pub ondragenter: EventHandler,
    pub ondragleave: EventHandler,
    pub ondragover: EventHandler,
    pub ondragstart: EventHandler,
    pub ondrop: EventHandler,
    pub ondurationchange: EventHandler,
    pub onemptied: EventHandler,
    pub onended: EventHandler,
    pub onerror: OnErrorEventHandler,
    pub onfocus: EventHandler,
    pub onformdata: EventHandler,
    pub oninput: EventHandler,
    pub oninvalid: EventHandler,
    pub onkeydown: EventHandler,
    pub onkeypress: EventHandler,
    pub onkeyup: EventHandler,
    pub onload: EventHandler,
    pub onloadeddata: EventHandler,
    pub onloadedmetadata: EventHandler,
    pub onloadstart: EventHandler,
    pub onmousedown: EventHandler,
    pub onmouseenter: EventHandler,
    pub onmouseleave: EventHandler,
    pub onmousemove: EventHandler,
    pub onmouseout: EventHandler,
    pub onmouseover: EventHandler,
    pub onmouseup: EventHandler,
    pub onmousewheel: EventHandler,
    pub onoverscrollcancel: EventHandler,
    pub onoverscrollchanging: EventHandler,
    pub onoverscrollend: EventHandler,
    pub onoverscrollstart: EventHandler,
    pub onpause: EventHandler,
    pub onplay: EventHandler,
    pub onplaying: EventHandler,
    pub onprogress: EventHandler,
    pub onratechange: EventHandler,
    pub onreset: EventHandler,
    pub onresize: EventHandler,
    pub onscroll: EventHandler,
    pub onscrollend: EventHandler,
    pub onsecuritypolicyviolation: EventHandler,
    pub onseeked: EventHandler,
    pub onseeking: EventHandler,
    pub onselect: EventHandler,
    pub onslotchange: EventHandler,
    pub onscrollsnapchange: EventHandler,
    pub onscrollsnapchanging: EventHandler,
    pub onstalled: EventHandler,
    pub onsubmit: EventHandler,
    pub onsuspend: EventHandler,
    pub ontimeupdate: EventHandler,
    pub ontoggle: EventHandler,
    pub onvolumechange: EventHandler,
    pub onwaiting: EventHandler,
    pub onwebkitanimationend: EventHandler,
    pub onwebkitanimationiteration: EventHandler,
    pub onwebkitanimationstart: EventHandler,
    pub onwebkittransitionend: EventHandler,
    pub onwheel: EventHandler,
    pub onauxclick: EventHandler,
    pub ongotpointercapture: EventHandler,
    pub onlostpointercapture: EventHandler,
    pub onpointerdown: EventHandler,
    pub onpointermove: EventHandler,
    pub onpointerrawupdate: EventHandler,
    pub onpointerup: EventHandler,
    pub onpointercancel: EventHandler,
    pub onpointerover: EventHandler,
    pub onpointerout: EventHandler,
    pub onpointerenter: EventHandler,
    pub onpointerleave: EventHandler,
    pub ontouchcancel: EventHandler,
    pub ontouchend: EventHandler,
    pub ontouchmove: EventHandler,
    pub ontouchstart: EventHandler,
    pub onselectstart: EventHandler,
    pub onselectionchange: EventHandler,
    pub onanimationcancel: EventHandler,
    pub onanimationend: EventHandler,
    pub onanimationiteration: EventHandler,
    pub onanimationstart: EventHandler,
    pub ontransitionrun: EventHandler,
    pub ontransitionstart: EventHandler,
    pub ontransitionend: EventHandler,
    pub ontransitioncancel: EventHandler,
    pub onbeforexrselect: EventHandler,
    pub oncopy: EventHandler,
    pub oncut: EventHandler,
    pub onpaste: EventHandler,
    pub dataset: DOMStringMap,
    pub nonce: String,
    pub autofocus: bool,
    pub tab_index: i32,
    pub focusgroup: String,
    pub style: CSSStyleDeclaration,
    pub attribute_style_map: StylePropertyMap,
}

#[derive(Debug, Clone, Default)]
pub struct HTMLEmbedElement {
    pub type: String,
    pub width: String,
    pub height: String,
    pub align: String,
    pub name: String,
}

#[derive(Debug, Clone, Default)]
pub struct HTMLFencedFrameElement {
    pub config: FencedFrameConfig,
    pub width: String,
    pub height: String,
    pub allow: String,
    pub sandbox: DOMTokenList,
}

#[derive(Debug, Clone, Default)]
pub struct HTMLFieldSetElement {
    pub disabled: bool,
    pub form: HTMLElement,
    pub name: String,
    pub type: String,
    pub elements: HTMLCollection,
    pub will_validate: bool,
    pub validity: ValidityState,
    pub validation_message: String,
}

#[derive(Debug, Clone, Default)]
pub struct HTMLFontElement {
    pub color: String,
    pub face: String,
    pub size: String,
}

#[derive(Debug, Clone, Default)]
pub struct HTMLFormControlsCollection {
}

#[derive(Debug, Clone, Default)]
pub struct HTMLFormElement {
    pub accept_charset: String,
    pub action: String,
    pub autocomplete: String,
    pub enctype: String,
    pub encoding: String,
    pub method: String,
    pub name: String,
    pub no_validate: bool,
    pub target: String,
    pub rel: String,
    pub rel_list: DOMTokenList,
    pub elements: HTMLFormControlsCollection,
    pub length: i32,
}

#[derive(Debug, Clone, Default)]
pub struct HTMLFrameElement {
    pub name: String,
    pub scrolling: String,
    pub src: String,
    pub frame_border: String,
    pub long_desc: String,
    pub no_resize: bool,
    pub content_document: Document,
    pub content_window: Window,
    pub margin_height: String,
    pub margin_width: String,
}

#[derive(Debug, Clone, Default)]
pub struct HTMLFrameSetElement {
    pub cols: String,
    pub rows: String,
    pub onblur: EventHandler,
    pub onerror: OnErrorEventHandler,
    pub onfocus: EventHandler,
    pub onload: EventHandler,
    pub onresize: EventHandler,
    pub onscroll: EventHandler,
    pub onorientationchange: EventHandler,
    pub onafterprint: EventHandler,
    pub onbeforeprint: EventHandler,
    pub onbeforeunload: OnBeforeUnloadEventHandler,
    pub onhashchange: EventHandler,
    pub onlanguagechange: EventHandler,
    pub onmessage: EventHandler,
    pub onmessageerror: EventHandler,
    pub onmove: EventHandler,
    pub onoffline: EventHandler,
    pub ononline: EventHandler,
    pub onpagehide: EventHandler,
    pub onpageshow: EventHandler,
    pub onpopstate: EventHandler,
    pub onrejectionhandled: EventHandler,
    pub onstorage: EventHandler,
    pub ontimezonechange: EventHandler,
    pub onunhandledrejection: EventHandler,
    pub onunload: EventHandler,
    pub ongamepadconnected: EventHandler,
    pub ongamepaddisconnected: EventHandler,
    pub ongamepadrawinputchanged: EventHandler,
}

#[derive(Debug, Clone, Default)]
pub struct HTMLGeolocationElement {
    pub onlocation: EventHandler,
    pub position: GeolocationPosition,
    pub error: GeolocationPositionError,
    pub accuracymode: String,
    pub autolocate: bool,
    pub watch: bool,
    pub is_valid: bool,
    pub invalid_reason: String,
    pub initial_permission_status: PermissionState,
    pub permission_status: PermissionState,
    pub onpromptaction: EventHandler,
    pub onpromptdismiss: EventHandler,
    pub onvalidationstatuschange: EventHandler,
}

#[derive(Debug, Clone, Default)]
pub struct HTMLHRElement {
    pub align: String,
    pub color: String,
    pub no_shade: bool,
    pub size: String,
    pub width: String,
}

#[derive(Debug, Clone, Default)]
pub struct HTMLHeadElement {
}

#[derive(Debug, Clone, Default)]
pub struct HTMLHeadingElement {
    pub align: String,
}

#[derive(Debug, Clone, Default)]
pub struct HTMLHtmlElement {
    pub version: String,
}

#[derive(Debug, Clone, Default)]
pub struct HTMLIFrameElement {
    pub src: String,
    pub name: String,
    pub sandbox: DOMTokenList,
    pub allow_fullscreen: bool,
    pub width: String,
    pub height: String,
    pub content_document: Document,
    pub content_window: Window,
    pub referrer_policy: String,
    pub csp: String,
    pub allow: String,
    pub feature_policy: FeaturePolicy,
    pub policy: String,
    pub loading: String,
    pub private_token: String,
    pub browsing_topics: bool,
    pub ad_auction_headers: bool,
    pub credentialless: bool,
    pub align: String,
    pub scrolling: String,
    pub frame_border: String,
    pub long_desc: String,
    pub margin_height: String,
    pub margin_width: String,
    pub allow_payment_request: bool,
    pub shared_storage_writable: bool,
}

#[derive(Debug, Clone, Default)]
pub struct HTMLImageElement {
    pub alt: String,
    pub src: String,
    pub srcset: String,
    pub sizes: String,
    pub cross_origin: String,
    pub use_map: String,
    pub is_map: bool,
    pub width: u32,
    pub height: u32,
    pub natural_width: u32,
    pub natural_height: u32,
    pub complete: bool,
    pub current_src: String,
    pub referrer_policy: String,
    pub decoding: String,
    pub fetch_priority: String,
    pub loading: String,
    pub name: String,
    pub lowsrc: String,
    pub align: String,
    pub hspace: u32,
    pub vspace: u32,
    pub long_desc: String,
    pub border: String,
    pub x: i32,
    pub y: i32,
    pub browsing_topics: bool,
    pub attribution_src: String,
    pub shared_storage_writable: bool,
}

#[derive(Debug, Clone, Default)]
pub struct HTMLInputElement {
    pub accept: String,
    pub alt: String,
    pub autocomplete: String,
    pub default_checked: bool,
    pub checked: bool,
    pub dir_name: String,
    pub disabled: bool,
    pub form: HTMLElement,
    pub files: FileList,
    pub form_action: String,
    pub form_enctype: String,
    pub form_method: String,
    pub form_no_validate: bool,
    pub form_target: String,
    pub height: u32,
    pub indeterminate: bool,
    pub list: HTMLElement,
    pub max: String,
    pub max_length: i32,
    pub min: String,
    pub min_length: i32,
    pub multiple: bool,
    pub name: String,
    pub pattern: String,
    pub placeholder: String,
    pub read_only: bool,
    pub required: bool,
    pub size: u32,
    pub src: String,
    pub step: String,
    pub type: String,
    pub default_value: String,
    pub value: String,
    pub value_as_number: f64,
    pub width: u32,
    pub will_validate: bool,
    pub validity: ValidityState,
    pub validation_message: String,
    pub labels: NodeList,
    pub selection_start: u32,
    pub selection_end: u32,
    pub selection_direction: String,
    pub align: String,
    pub use_map: String,
    pub capture: String,
    pub webkitdirectory: bool,
    pub incremental: bool,
    pub webkit_entries: Vec<Entry>,
    pub popover_target_element: Element,
    pub popover_target_action: String,
}

#[derive(Debug, Clone, Default)]
pub struct HTMLInstallElement {
    pub install_u_r_l: String,
    pub manifest_id: String,
    pub is_valid: bool,
    pub invalid_reason: String,
    pub initial_permission_status: PermissionState,
    pub permission_status: PermissionState,
    pub onpromptaction: EventHandler,
    pub onpromptdismiss: EventHandler,
    pub onvalidationstatuschange: EventHandler,
}

#[derive(Debug, Clone, Default)]
pub struct HTMLLIElement {
    pub value: i32,
    pub type: String,
}

#[derive(Debug, Clone, Default)]
pub struct HTMLLabelElement {
    pub form: HTMLElement,
    pub html_for: String,
    pub control: HTMLElement,
}

#[derive(Debug, Clone, Default)]
pub struct HTMLLegendElement {
    pub form: HTMLElement,
    pub align: String,
}

#[derive(Debug, Clone, Default)]
pub struct HTMLLinkElement {
    pub disabled: bool,
    pub href: String,
    pub cross_origin: String,
    pub rel: String,
    pub rel_list: DOMTokenList,
    pub media: String,
    pub hreflang: String,
    pub type: String,
    pub as: String,
    pub referrer_policy: String,
    pub sizes: DOMTokenList,
    pub fetch_priority: String,
    pub image_srcset: String,
    pub image_sizes: String,
    pub charset: String,
    pub rev: String,
    pub target: String,
    pub sheet: StyleSheet,
    pub integrity: String,
    pub blocking: DOMTokenList,
}

#[derive(Debug, Clone, Default)]
pub struct HTMLLoginElement {
}

#[derive(Debug, Clone, Default)]
pub struct HTMLMapElement {
    pub name: String,
    pub areas: HTMLCollection,
}

#[derive(Debug, Clone, Default)]
pub struct HTMLMarqueeElement {
    pub behavior: String,
    pub bg_color: String,
    pub direction: String,
    pub height: String,
    pub hspace: u32,
    pub loop: i32,
    pub scroll_amount: u32,
    pub scroll_delay: u32,
    pub true_speed: bool,
    pub vspace: u32,
    pub width: String,
}

#[derive(Debug, Clone, Default)]
pub struct HTMLMediaElement {
    pub error: MediaError,
    pub src: String,
    pub current_src: String,
    pub cross_origin: String,
    pub network_state: u16,
    pub preload: String,
    pub loading: String,
    pub buffered: TimeRanges,
    pub ready_state: u16,
    pub seeking: bool,
    pub current_time: f64,
    pub duration: f64,
    pub paused: bool,
    pub default_playback_rate: f64,
    pub playback_rate: f64,
    pub played: TimeRanges,
    pub seekable: TimeRanges,
    pub ended: bool,
    pub autoplay: bool,
    pub loop: bool,
    pub latency_hint: f64,
    pub preserves_pitch: bool,
    pub controls: bool,
    pub controls_list: DOMTokenList,
    pub volume: f64,
    pub muted: bool,
    pub default_muted: bool,
    pub audio_tracks: AudioTrackList,
    pub video_tracks: VideoTrackList,
    pub text_tracks: TextTrackList,
    pub webkit_audio_decoded_byte_count: u64,
    pub webkit_video_decoded_byte_count: u64,
    pub sink_id: String,
    pub media_keys: MediaKeys,
    pub onencrypted: EventHandler,
    pub onwaitingforkey: EventHandler,
    pub remote: RemotePlayback,
    pub disable_remote_playback: bool,
    pub src_object: MediaProvider,
}

#[derive(Debug, Clone, Default)]
pub struct HTMLMenuBarElement {
}

#[derive(Debug, Clone, Default)]
pub struct HTMLMenuElement {
    pub compact: bool,
}

#[derive(Debug, Clone, Default)]
pub struct HTMLMenuItemElement {
    pub disabled: bool,
    pub checked: bool,
    pub default_checked: bool,
    pub command_for_element: Element,
    pub command: String,
    pub interest_for_element: Element,
}

#[derive(Debug, Clone, Default)]
pub struct HTMLMenuListElement {
}

#[derive(Debug, Clone, Default)]
pub struct HTMLMetaElement {
    pub name: String,
    pub http_equiv: String,
    pub content: String,
    pub media: String,
    pub scheme: String,
}

#[derive(Debug, Clone, Default)]
pub struct HTMLMeterElement {
    pub value: f64,
    pub min: f64,
    pub max: f64,
    pub low: f64,
    pub high: f64,
    pub optimum: f64,
    pub labels: NodeList,
}

#[derive(Debug, Clone, Default)]
pub struct HTMLModElement {
    pub cite: String,
    pub date_time: String,
}

#[derive(Debug, Clone, Default)]
pub struct HTMLOListElement {
    pub reversed: bool,
    pub start: i32,
    pub type: String,
    pub compact: bool,
}

#[derive(Debug, Clone, Default)]
pub struct HTMLObjectElement {
    pub type: String,
    pub name: String,
    pub use_map: String,
    pub form: HTMLElement,
    pub width: String,
    pub height: String,
    pub content_document: Document,
    pub content_window: Window,
    pub will_validate: bool,
    pub validity: ValidityState,
    pub validation_message: String,
    pub align: String,
    pub archive: String,
    pub code: String,
    pub declare: bool,
    pub hspace: u32,
    pub standby: String,
    pub vspace: u32,
    pub code_type: String,
    pub border: String,
}

#[derive(Debug, Clone, Default)]
pub struct HTMLOptGroupElement {
    pub disabled: bool,
    pub label: String,
}

#[derive(Debug, Clone, Default)]
pub struct HTMLOptionElement {
    pub disabled: bool,
    pub form: HTMLElement,
    pub label: String,
    pub default_selected: bool,
    pub selected: bool,
    pub value: String,
    pub text: String,
    pub index: i32,
}

#[derive(Debug, Clone, Default)]
pub struct HTMLOptionsCollection {
    pub length: u32,
    pub selected_index: i32,
}

#[derive(Debug, Clone, Default)]
pub struct HTMLOutputElement {
    pub html_for: DOMTokenList,
    pub form: HTMLElement,
    pub name: String,
    pub type: String,
    pub default_value: String,
    pub value: String,
    pub will_validate: bool,
    pub validity: ValidityState,
    pub validation_message: String,
    pub labels: NodeList,
}

#[derive(Debug, Clone, Default)]
pub struct HTMLParagraphElement {
    pub align: String,
}

#[derive(Debug, Clone, Default)]
pub struct HTMLParamElement {
    pub name: String,
    pub value: String,
    pub type: String,
    pub value_type: String,
}

#[derive(Debug, Clone, Default)]
pub struct HTMLPictureElement {
}

#[derive(Debug, Clone, Default)]
pub struct HTMLPreElement {
    pub width: i32,
}

#[derive(Debug, Clone, Default)]
pub struct HTMLProgressElement {
    pub value: f64,
    pub max: f64,
    pub position: f64,
    pub labels: NodeList,
}

#[derive(Debug, Clone, Default)]
pub struct HTMLQuoteElement {
    pub cite: String,
}

#[derive(Debug, Clone, Default)]
pub struct HTMLScriptElement {
    pub type: String,
    pub no_module: bool,
    pub charset: String,
    pub async: bool,
    pub defer: bool,
    pub cross_origin: String,
    pub referrer_policy: String,
    pub fetch_priority: String,
    pub cache_hint: String,
    pub event: String,
    pub html_for: String,
    pub integrity: String,
    pub signature: String,
    pub blocking: DOMTokenList,
    pub attribution_src: String,
}

#[derive(Debug, Clone, Default)]
pub struct HTMLSelectElement {
    pub autocomplete: String,
    pub disabled: bool,
    pub form: HTMLElement,
    pub multiple: bool,
    pub name: String,
    pub required: bool,
    pub size: u32,
    pub type: String,
    pub options: HTMLOptionsCollection,
    pub length: u32,
    pub selected_options: HTMLCollection,
    pub selected_index: i32,
    pub value: String,
    pub will_validate: bool,
    pub validity: ValidityState,
    pub validation_message: String,
    pub labels: NodeList,
    pub selected_content_element: HTMLSelectedContentElement,
}

#[derive(Debug, Clone, Default)]
pub struct HTMLSelectedContentElement {
}

#[derive(Debug, Clone, Default)]
pub struct HTMLSlotElement {
    pub name: String,
}

#[derive(Debug, Clone, Default)]
pub struct HTMLSourceElement {
    pub src: String,
    pub type: String,
    pub srcset: String,
    pub sizes: String,
    pub media: String,
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, Clone, Default)]
pub struct HTMLSpanElement {
}

#[derive(Debug, Clone, Default)]
pub struct HTMLStyleElement {
    pub disabled: bool,
    pub media: String,
    pub type: String,
    pub sheet: StyleSheet,
    pub blocking: DOMTokenList,
}

#[derive(Debug, Clone, Default)]
pub struct HTMLSubmitButtonBehavior {
    pub disabled: bool,
    pub form: HTMLFormElement,
    pub form_action: String,
    pub form_enctype: String,
    pub form_method: String,
    pub form_no_validate: bool,
    pub form_target: String,
    pub labels: NodeList,
    pub name: String,
    pub value: String,
}

#[derive(Debug, Clone, Default)]
pub struct HTMLTableCaptionElement {
    pub align: String,
}

#[derive(Debug, Clone, Default)]
pub struct HTMLTableCellElement {
    pub col_span: u32,
    pub row_span: u32,
    pub headers: String,
    pub cell_index: i32,
    pub align: String,
    pub axis: String,
    pub height: String,
    pub width: String,
    pub ch: String,
    pub ch_off: String,
    pub no_wrap: bool,
    pub v_align: String,
    pub bg_color: String,
    pub abbr: String,
    pub scope: String,
}

#[derive(Debug, Clone, Default)]
pub struct HTMLTableColElement {
    pub span: u32,
    pub align: String,
    pub ch: String,
    pub ch_off: String,
    pub v_align: String,
    pub width: String,
}

#[derive(Debug, Clone, Default)]
pub struct HTMLTableElement {
    pub caption: HTMLTableCaptionElement,
    pub t_head: HTMLTableSectionElement,
    pub t_foot: HTMLTableSectionElement,
    pub t_bodies: HTMLCollection,
    pub rows: HTMLCollection,
    pub align: String,
    pub border: String,
    pub frame: String,
    pub rules: String,
    pub summary: String,
    pub width: String,
    pub bg_color: String,
    pub cell_padding: String,
    pub cell_spacing: String,
}

#[derive(Debug, Clone, Default)]
pub struct HTMLTableRowElement {
    pub row_index: i32,
    pub section_row_index: i32,
    pub cells: HTMLCollection,
    pub align: String,
    pub ch: String,
    pub ch_off: String,
    pub v_align: String,
    pub bg_color: String,
}

#[derive(Debug, Clone, Default)]
pub struct HTMLTableSectionElement {
    pub rows: HTMLCollection,
    pub align: String,
    pub ch: String,
    pub ch_off: String,
    pub v_align: String,
}

#[derive(Debug, Clone, Default)]
pub struct HTMLTemplateElement {
    pub content: DocumentFragment,
    pub shadow_root_mode: String,
    pub shadow_root_delegates_focus: bool,
    pub shadow_root_clonable: bool,
    pub shadow_root_serializable: bool,
    pub shadow_root_adopted_style_sheets: String,
    pub shadow_root_custom_element_registry: String,
    pub html_for: String,
}

#[derive(Debug, Clone, Default)]
pub struct HTMLTextAreaElement {
    pub autocomplete: String,
    pub cols: u32,
    pub dir_name: String,
    pub disabled: bool,
    pub form: HTMLElement,
    pub max_length: i32,
    pub min_length: i32,
    pub name: String,
    pub placeholder: String,
    pub read_only: bool,
    pub required: bool,
    pub rows: u32,
    pub wrap: String,
    pub type: String,
    pub default_value: String,
    pub value: String,
    pub text_length: u32,
    pub will_validate: bool,
    pub validity: ValidityState,
    pub validation_message: String,
    pub labels: NodeList,
    pub selection_start: u32,
    pub selection_end: u32,
    pub selection_direction: String,
}

#[derive(Debug, Clone, Default)]
pub struct HTMLTimeElement {
    pub date_time: String,
}

#[derive(Debug, Clone, Default)]
pub struct HTMLTitleElement {
    pub text: String,
}

#[derive(Debug, Clone, Default)]
pub struct HTMLTrackElement {
    pub kind: String,
    pub src: String,
    pub srclang: String,
    pub label: String,
    pub default: bool,
    pub ready_state: u16,
    pub track: TextTrack,
}

#[derive(Debug, Clone, Default)]
pub struct HTMLUListElement {
    pub compact: bool,
    pub type: String,
}

#[derive(Debug, Clone, Default)]
pub struct HTMLUnknownElement {
}

#[derive(Debug, Clone, Default)]
pub struct HTMLUserMediaElement {
    pub type: String,
    pub onstream: EventHandler,
    pub stream: MediaStream,
    pub is_valid: bool,
    pub invalid_reason: String,
    pub initial_permission_status: PermissionState,
    pub permission_status: PermissionState,
    pub onpromptaction: EventHandler,
    pub onpromptdismiss: EventHandler,
    pub onvalidationstatuschange: EventHandler,
}

#[derive(Debug, Clone, Default)]
pub struct HTMLVideoElement {
    pub width: u32,
    pub height: u32,
    pub video_width: u32,
    pub video_height: u32,
    pub poster: String,
    pub webkit_decoded_frame_count: u32,
    pub webkit_dropped_frame_count: u32,
    pub plays_inline: bool,
    pub onenterpictureinpicture: EventHandler,
    pub onleavepictureinpicture: EventHandler,
    pub disable_picture_in_picture: bool,
}

#[derive(Debug, Clone, Default)]
pub struct HandwritingDrawing {
}

#[derive(Debug, Clone, Default)]
pub struct HandwritingRecognizer {
}

#[derive(Debug, Clone, Default)]
pub struct HandwritingStroke {
}

#[derive(Debug, Clone, Default)]
pub struct HashChangeEvent {
    pub old_u_r_l: String,
    pub new_u_r_l: String,
}

#[derive(Debug, Clone, Default)]
pub struct Headers {
}

#[derive(Debug, Clone, Default)]
pub struct Highlight {
    pub priority: i32,
    pub type: HighlightType,
}

#[derive(Debug, Clone, Default)]
pub struct HighlightRegistry {
}

#[derive(Debug, Clone, Default)]
pub struct History {
    pub length: u32,
    pub scroll_restoration: ScrollRestoration,
}

#[derive(Debug, Clone, Default)]
pub struct HitTestLayerRect {
    pub layer_rect: DOMRectReadOnly,
    pub hit_test_rect: DOMRectReadOnly,
}

#[derive(Debug, Clone, Default)]
pub struct HitTestLayerRectList {
    pub length: u32,
}

#[derive(Debug, Clone, Default)]
pub struct IDBCursor {
    pub direction: IDBCursorDirection,
    pub request: IDBRequest,
}

#[derive(Debug, Clone, Default)]
pub struct IDBCursorWithValue {
}

#[derive(Debug, Clone, Default)]
pub struct IDBDatabase {
    pub name: String,
    pub version: u64,
    pub object_store_names: DOMStringList,
    pub onabort: EventHandler,
    pub onclose: EventHandler,
    pub onerror: EventHandler,
    pub onversionchange: EventHandler,
}

#[derive(Debug, Clone, Default)]
pub struct IDBFactory {
}

#[derive(Debug, Clone, Default)]
pub struct IDBIndex {
    pub name: String,
    pub object_store: IDBObjectStore,
    pub multi_entry: bool,
    pub unique: bool,
}

#[derive(Debug, Clone, Default)]
pub struct IDBKeyRange {
    pub lower_open: bool,
    pub upper_open: bool,
}

#[derive(Debug, Clone, Default)]
pub struct IDBObjectStore {
    pub name: String,
    pub index_names: DOMStringList,
    pub transaction: IDBTransaction,
    pub auto_increment: bool,
}

#[derive(Debug, Clone, Default)]
pub struct IDBOpenDBRequest {
    pub onblocked: EventHandler,
    pub onupgradeneeded: EventHandler,
}

#[derive(Debug, Clone, Default)]
pub struct IDBRecord {
}

#[derive(Debug, Clone, Default)]
pub struct IDBRequest {
    pub error: DOMException,
    pub transaction: IDBTransaction,
    pub ready_state: IDBRequestReadyState,
    pub onsuccess: EventHandler,
    pub onerror: EventHandler,
}

#[derive(Debug, Clone, Default)]
pub struct IDBTransaction {
    pub object_store_names: DOMStringList,
    pub mode: IDBTransactionMode,
    pub durability: IDBTransactionDurability,
    pub db: IDBDatabase,
    pub error: DOMException,
    pub onabort: EventHandler,
    pub oncomplete: EventHandler,
    pub onerror: EventHandler,
}

#[derive(Debug, Clone, Default)]
pub struct IDBVersionChangeEvent {
    pub old_version: u64,
    pub new_version: u64,
    pub data_loss: IDBDataLossAmount,
    pub data_loss_message: String,
}

#[derive(Debug, Clone, Default)]
pub struct IIRFilterNode {
}

#[derive(Debug, Clone, Default)]
pub struct IdentityCredential {
    pub is_auto_selected: bool,
    pub config_u_r_l: String,
}

#[derive(Debug, Clone, Default)]
pub struct IdentityCredentialError {
    pub code: String,
    pub error: String,
    pub url: String,
}

#[derive(Debug, Clone, Default)]
pub struct IdentityProvider {
}

#[derive(Debug, Clone, Default)]
pub struct IdleDeadline {
    pub did_timeout: bool,
}

#[derive(Debug, Clone, Default)]
pub struct IdleDetector {
    pub user_state: UserIdleState,
    pub screen_state: ScreenIdleState,
    pub onchange: EventHandler,
}

#[derive(Debug, Clone, Default)]
pub struct ImageBitmap {
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, Clone, Default)]
pub struct ImageBitmapRenderingContext {
}

#[derive(Debug, Clone, Default)]
pub struct ImageCapture {
    pub track: MediaStreamTrack,
}

#[derive(Debug, Clone, Default)]
pub struct ImageData {
    pub width: u32,
    pub height: u32,
    pub color_space: PredefinedColorSpace,
    pub pixel_format: ImageDataPixelFormat,
    pub data: ImageDataArray,
}

#[derive(Debug, Clone, Default)]
pub struct ImageDecoder {
    pub type: String,
    pub complete: bool,
    pub tracks: ImageTrackList,
}

#[derive(Debug, Clone, Default)]
pub struct ImageTrack {
    pub frame_count: u32,
    pub animated: bool,
    pub repetition_count: f64,
    pub selected: bool,
}

#[derive(Debug, Clone, Default)]
pub struct ImageTrackList {
    pub length: u32,
    pub selected_index: i32,
    pub selected_track: ImageTrack,
}

#[derive(Debug, Clone, Default)]
pub struct Ink {
}

#[derive(Debug, Clone, Default)]
pub struct InputDeviceCapabilities {
    pub fires_touch_events: bool,
}

#[derive(Debug, Clone, Default)]
pub struct InputDeviceInfo {
}

#[derive(Debug, Clone, Default)]
pub struct InputEvent {
    pub data: String,
    pub is_composing: bool,
    pub input_type: String,
    pub data_transfer: DataTransfer,
}

#[derive(Debug, Clone, Default)]
pub struct InspectorOverlayHost {
}

#[derive(Debug, Clone, Default)]
pub struct InstallEvent {
}

#[derive(Debug, Clone, Default)]
pub struct IntegrityViolationReportBody {
    pub document_u_r_l: String,
    pub blocked_u_r_l: String,
    pub destination: String,
    pub report_only: bool,
}

#[derive(Debug, Clone, Default)]
pub struct InteractionContentfulPaint {
    pub render_time: DOMHighResTimeStamp,
    pub load_time: DOMHighResTimeStamp,
    pub size: u64,
    pub id: String,
    pub url: String,
    pub element: Element,
    pub interaction_id: u64,
    pub paint_time: DOMHighResTimeStamp,
    pub presentation_time: DOMHighResTimeStamp,
}

#[derive(Debug, Clone, Default)]
pub struct InterestEvent {
    pub source: Element,
}

#[derive(Debug, Clone, Default)]
pub struct InternalSettings {
}

#[derive(Debug, Clone, Default)]
pub struct Internals {
    pub page_popup_window: Window,
    pub settings: InternalSettings,
    pub runtime_flags: InternalRuntimeFlags,
    pub worker_thread_count: u32,
    pub cursor_update_pending: bool,
    pub visible_selection_anchor_node: Node,
    pub visible_selection_anchor_offset: u32,
    pub visible_selection_focus_node: Node,
    pub visible_selection_focus_offset: u32,
    pub text_affinity: String,
    pub length: u32,
    pub unscopable_attribute: String,
    pub overlay_scrollbars_enabled: bool,
    pub peer_connection_count_limit: i32,
}

#[derive(Debug, Clone, Default)]
pub struct InternalsUkmRecorder {
}

#[derive(Debug, Clone, Default)]
pub struct IntersectionObserver {
    pub root: Node,
    pub root_margin: String,
    pub scroll_margin: String,
    pub thresholds: Vec<f64>,
    pub delay: DOMHighResTimeStamp,
    pub track_visibility: bool,
}

#[derive(Debug, Clone, Default)]
pub struct IntersectionObserverEntry {
    pub time: DOMHighResTimeStamp,
    pub root_bounds: DOMRectReadOnly,
    pub bounding_client_rect: DOMRectReadOnly,
    pub intersection_rect: DOMRectReadOnly,
    pub is_intersecting: bool,
    pub is_visible: bool,
    pub intersection_ratio: f64,
    pub target: Element,
}

#[derive(Debug, Clone, Default)]
pub struct InterventionReportBody {
    pub id: String,
    pub message: String,
    pub source_file: String,
    pub line_number: u32,
    pub column_number: u32,
}

#[derive(Debug, Clone, Default)]
pub struct IntrinsicSizes {
    pub min_content_size: f64,
    pub max_content_size: f64,
}

#[derive(Debug, Clone, Default)]
pub struct IsolatedWebApp {
}

#[derive(Debug, Clone, Default)]
pub struct KHRParallelShaderCompile {
}

#[derive(Debug, Clone, Default)]
pub struct Keyboard {
}

#[derive(Debug, Clone, Default)]
pub struct KeyboardEvent {
    pub key: String,
    pub code: String,
    pub location: u32,
    pub ctrl_key: bool,
    pub shift_key: bool,
    pub alt_key: bool,
    pub meta_key: bool,
    pub repeat: bool,
    pub is_composing: bool,
    pub char_code: i32,
    pub key_code: i32,
}

#[derive(Debug, Clone, Default)]
pub struct KeyboardLayoutMap {
}

#[derive(Debug, Clone, Default)]
pub struct KeyframeEffect {
    pub target: Element,
    pub pseudo_element: CSSOMString,
    pub composite: CompositeOperation,
    pub iteration_composite: IterationCompositeOperation,
}

#[derive(Debug, Clone, Default)]
pub struct LanguageDetector {
    pub expected_input_languages: Vec<String>,
    pub input_quota: f64,
}

#[derive(Debug, Clone, Default)]
pub struct LanguageModel {
    pub context_usage: f64,
    pub context_window: f64,
    pub input_usage: f64,
    pub input_quota: f64,
    pub top_k: u32,
    pub temperature: f64,
    pub sampling_mode: LanguageModelSamplingMode,
    pub onquotaoverflow: EventHandler,
    pub oncontextoverflow: EventHandler,
}

#[derive(Debug, Clone, Default)]
pub struct LanguageModelParams {
    pub default_top_k: u32,
    pub max_top_k: u32,
    pub default_temperature: f64,
    pub max_temperature: f64,
}

#[derive(Debug, Clone, Default)]
pub struct LanguageModelToolCall {
    pub call_i_d: String,
    pub name: String,
}

#[derive(Debug, Clone, Default)]
pub struct LanguageModelToolError {
    pub call_i_d: String,
    pub name: String,
    pub error_message: String,
}

#[derive(Debug, Clone, Default)]
pub struct LanguageModelToolSuccess {
    pub call_i_d: String,
    pub name: String,
    pub result: Vec<LanguageModelToolResultContent>,
}

#[derive(Debug, Clone, Default)]
pub struct LargestContentfulPaint {
    pub render_time: DOMHighResTimeStamp,
    pub load_time: DOMHighResTimeStamp,
    pub size: u64,
    pub id: String,
    pub url: String,
    pub element: Element,
    pub paint_time: DOMHighResTimeStamp,
    pub presentation_time: DOMHighResTimeStamp,
}

#[derive(Debug, Clone, Default)]
pub struct LaunchParams {
    pub target_u_r_l: String,
    pub files: Vec<FileSystemHandle>,
}

#[derive(Debug, Clone, Default)]
pub struct LaunchQueue {
}

#[derive(Debug, Clone, Default)]
pub struct LayoutChild {
    pub style_map: StylePropertyMapReadOnly,
}

#[derive(Debug, Clone, Default)]
pub struct LayoutConstraints {
    pub fixed_inline_size: f64,
    pub fixed_block_size: f64,
}

#[derive(Debug, Clone, Default)]
pub struct LayoutEdges {
    pub inline_start: f64,
    pub inline_end: f64,
    pub block_start: f64,
    pub block_end: f64,
    pub inline: f64,
    pub block: f64,
}

#[derive(Debug, Clone, Default)]
pub struct LayoutFragment {
    pub inline_size: f64,
    pub block_size: f64,
    pub inline_offset: f64,
    pub block_offset: f64,
    pub baseline: f64,
}

#[derive(Debug, Clone, Default)]
pub struct LayoutShift {
    pub value: f64,
    pub had_recent_input: bool,
    pub last_input_time: DOMHighResTimeStamp,
    pub sources: Vec<LayoutShiftAttribution>,
}

#[derive(Debug, Clone, Default)]
pub struct LayoutShiftAttribution {
    pub node: Node,
    pub previous_rect: DOMRectReadOnly,
    pub current_rect: DOMRectReadOnly,
}

#[derive(Debug, Clone, Default)]
pub struct LayoutWorkletGlobalScope {
}

#[derive(Debug, Clone, Default)]
pub struct LinearAccelerationSensor {
}

#[derive(Debug, Clone, Default)]
pub struct Location {
    pub ancestor_origins: DOMStringList,
    pub href: String,
    pub origin: String,
    pub protocol: String,
    pub host: String,
    pub hostname: String,
    pub port: String,
    pub pathname: String,
    pub search: String,
    pub hash: String,
}

#[derive(Debug, Clone, Default)]
pub struct Lock {
    pub name: String,
    pub mode: LockMode,
}

#[derive(Debug, Clone, Default)]
pub struct LockManager {
}

#[derive(Debug, Clone, Default)]
pub struct LockedMode {
}

#[derive(Debug, Clone, Default)]
pub struct MIDIAccess {
    pub inputs: MIDIInputMap,
    pub outputs: MIDIOutputMap,
    pub sysex_enabled: bool,
    pub onstatechange: EventHandler,
}

#[derive(Debug, Clone, Default)]
pub struct MIDIConnectionEvent {
    pub port: MIDIPort,
}

#[derive(Debug, Clone, Default)]
pub struct MIDIInput {
    pub onmidimessage: EventHandler,
}

#[derive(Debug, Clone, Default)]
pub struct MIDIInputMap {
}

#[derive(Debug, Clone, Default)]
pub struct MIDIMessageEvent {
}

#[derive(Debug, Clone, Default)]
pub struct MIDIOutput {
}

#[derive(Debug, Clone, Default)]
pub struct MIDIOutputMap {
}

#[derive(Debug, Clone, Default)]
pub struct MIDIPort {
    pub connection: MIDIPortConnectionState,
    pub id: String,
    pub manufacturer: String,
    pub name: String,
    pub state: MIDIPortDeviceState,
    pub type: MIDIPortType,
    pub version: String,
    pub onstatechange: EventHandler,
}

#[derive(Debug, Clone, Default)]
pub struct ML {
}

#[derive(Debug, Clone, Default)]
pub struct MLContext {
}

#[derive(Debug, Clone, Default)]
pub struct MLGraph {
    pub devices: Vec<MLDeviceType>,
}

#[derive(Debug, Clone, Default)]
pub struct MLGraphBuilder {
}

#[derive(Debug, Clone, Default)]
pub struct MLOperand {
    pub data_type: MLOperandDataType,
    pub shape: Vec<u32>,
}

#[derive(Debug, Clone, Default)]
pub struct MLTensor {
    pub data_type: MLOperandDataType,
    pub shape: Vec<u32>,
    pub gpu_device: GPUDevice,
    pub readable: bool,
    pub writable: bool,
    pub constant: bool,
}

#[derive(Debug, Clone, Default)]
pub struct Magnetometer {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

#[derive(Debug, Clone, Default)]
pub struct MathMLElement {
    pub onabort: EventHandler,
    pub onbeforefilter: EventHandler,
    pub onbeforeinput: EventHandler,
    pub onbeforematch: EventHandler,
    pub onbeforetoggle: EventHandler,
    pub onblur: EventHandler,
    pub oncancel: EventHandler,
    pub oncanplay: EventHandler,
    pub oncanplaythrough: EventHandler,
    pub onchange: EventHandler,
    pub onclick: EventHandler,
    pub onclose: EventHandler,
    pub oncommand: EventHandler,
    pub oncomplete: EventHandler,
    pub oncontentvisibilityautostatechange: EventHandler,
    pub oncontextlost: EventHandler,
    pub oncontextmenu: EventHandler,
    pub oncontextrestored: EventHandler,
    pub oncuechange: EventHandler,
    pub ondblclick: EventHandler,
    pub ondrag: EventHandler,
    pub ondragend: EventHandler,
    pub ondragenter: EventHandler,
    pub ondragleave: EventHandler,
    pub ondragover: EventHandler,
    pub ondragstart: EventHandler,
    pub ondrop: EventHandler,
    pub ondurationchange: EventHandler,
    pub onemptied: EventHandler,
    pub onended: EventHandler,
    pub onerror: OnErrorEventHandler,
    pub onfocus: EventHandler,
    pub onformdata: EventHandler,
    pub oninput: EventHandler,
    pub oninvalid: EventHandler,
    pub onkeydown: EventHandler,
    pub onkeypress: EventHandler,
    pub onkeyup: EventHandler,
    pub onload: EventHandler,
    pub onloadeddata: EventHandler,
    pub onloadedmetadata: EventHandler,
    pub onloadstart: EventHandler,
    pub onmousedown: EventHandler,
    pub onmouseenter: EventHandler,
    pub onmouseleave: EventHandler,
    pub onmousemove: EventHandler,
    pub onmouseout: EventHandler,
    pub onmouseover: EventHandler,
    pub onmouseup: EventHandler,
    pub onmousewheel: EventHandler,
    pub onoverscrollcancel: EventHandler,
    pub onoverscrollchanging: EventHandler,
    pub onoverscrollend: EventHandler,
    pub onoverscrollstart: EventHandler,
    pub onpause: EventHandler,
    pub onplay: EventHandler,
    pub onplaying: EventHandler,
    pub onprogress: EventHandler,
    pub onratechange: EventHandler,
    pub onreset: EventHandler,
    pub onresize: EventHandler,
    pub onscroll: EventHandler,
    pub onscrollend: EventHandler,
    pub onsecuritypolicyviolation: EventHandler,
    pub onseeked: EventHandler,
    pub onseeking: EventHandler,
    pub onselect: EventHandler,
    pub onslotchange: EventHandler,
    pub onscrollsnapchange: EventHandler,
    pub onscrollsnapchanging: EventHandler,
    pub onstalled: EventHandler,
    pub onsubmit: EventHandler,
    pub onsuspend: EventHandler,
    pub ontimeupdate: EventHandler,
    pub ontoggle: EventHandler,
    pub onvolumechange: EventHandler,
    pub onwaiting: EventHandler,
    pub onwebkitanimationend: EventHandler,
    pub onwebkitanimationiteration: EventHandler,
    pub onwebkitanimationstart: EventHandler,
    pub onwebkittransitionend: EventHandler,
    pub onwheel: EventHandler,
    pub onauxclick: EventHandler,
    pub ongotpointercapture: EventHandler,
    pub onlostpointercapture: EventHandler,
    pub onpointerdown: EventHandler,
    pub onpointermove: EventHandler,
    pub onpointerrawupdate: EventHandler,
    pub onpointerup: EventHandler,
    pub onpointercancel: EventHandler,
    pub onpointerover: EventHandler,
    pub onpointerout: EventHandler,
    pub onpointerenter: EventHandler,
    pub onpointerleave: EventHandler,
    pub ontouchcancel: EventHandler,
    pub ontouchend: EventHandler,
    pub ontouchmove: EventHandler,
    pub ontouchstart: EventHandler,
    pub onselectstart: EventHandler,
    pub onselectionchange: EventHandler,
    pub onanimationcancel: EventHandler,
    pub onanimationend: EventHandler,
    pub onanimationiteration: EventHandler,
    pub onanimationstart: EventHandler,
    pub ontransitionrun: EventHandler,
    pub ontransitionstart: EventHandler,
    pub ontransitionend: EventHandler,
    pub ontransitioncancel: EventHandler,
    pub onbeforexrselect: EventHandler,
    pub oncopy: EventHandler,
    pub oncut: EventHandler,
    pub onpaste: EventHandler,
    pub dataset: DOMStringMap,
    pub nonce: String,
    pub autofocus: bool,
    pub tab_index: i32,
    pub focusgroup: String,
    pub style: CSSStyleDeclaration,
    pub attribute_style_map: StylePropertyMap,
}

#[derive(Debug, Clone, Default)]
pub struct MediaCapabilities {
}

#[derive(Debug, Clone, Default)]
pub struct MediaDeviceInfo {
    pub device_id: String,
    pub kind: MediaDeviceKind,
    pub label: String,
    pub group_id: String,
}

#[derive(Debug, Clone, Default)]
pub struct MediaDevices {
    pub ondevicechange: EventHandler,
}

#[derive(Debug, Clone, Default)]
pub struct MediaElementAudioSourceNode {
    pub media_element: HTMLMediaElement,
}

#[derive(Debug, Clone, Default)]
pub struct MediaEncryptedEvent {
    pub init_data_type: String,
}

#[derive(Debug, Clone, Default)]
pub struct MediaError {
    pub code: u16,
    pub message: String,
}

#[derive(Debug, Clone, Default)]
pub struct MediaIntegrityError {
    pub media_integrity_error_name: MediaIntegrityErrorName,
}

#[derive(Debug, Clone, Default)]
pub struct MediaIntegrityTokenProvider {
    pub cloud_project_number: u64,
}

#[derive(Debug, Clone, Default)]
pub struct MediaKeyMessageEvent {
    pub message_type: MediaKeyMessageType,
}

#[derive(Debug, Clone, Default)]
pub struct MediaKeySession {
    pub session_id: String,
    pub expiration: f64,
    pub key_statuses: MediaKeyStatusMap,
    pub onkeystatuseschange: EventHandler,
    pub onmessage: EventHandler,
}

#[derive(Debug, Clone, Default)]
pub struct MediaKeyStatusMap {
    pub size: u32,
}

#[derive(Debug, Clone, Default)]
pub struct MediaKeySystemAccess {
    pub key_system: String,
}

#[derive(Debug, Clone, Default)]
pub struct MediaKeys {
}

#[derive(Debug, Clone, Default)]
pub struct MediaList {
    pub media_text: String,
    pub length: u32,
}

#[derive(Debug, Clone, Default)]
pub struct MediaMetadata {
    pub title: String,
    pub artist: String,
    pub album: String,
    pub artwork: Vec<MediaImage>,
    pub chapter_info: Vec<ChapterInformation>,
}

#[derive(Debug, Clone, Default)]
pub struct MediaQueryList {
    pub media: String,
    pub matches: bool,
    pub onchange: EventHandler,
}

#[derive(Debug, Clone, Default)]
pub struct MediaQueryListEvent {
    pub media: String,
    pub matches: bool,
}

#[derive(Debug, Clone, Default)]
pub struct MediaRecorder {
    pub stream: MediaStream,
    pub mime_type: String,
    pub state: RecordingState,
    pub onstart: EventHandler,
    pub onstop: EventHandler,
    pub ondataavailable: EventHandler,
    pub onpause: EventHandler,
    pub onresume: EventHandler,
    pub onerror: EventHandler,
    pub video_bits_per_second: u32,
    pub audio_bits_per_second: u32,
    pub audio_bitrate_mode: BitrateMode,
}

#[derive(Debug, Clone, Default)]
pub struct MediaSession {
    pub metadata: MediaMetadata,
    pub playback_state: MediaSessionPlaybackState,
}

#[derive(Debug, Clone, Default)]
pub struct MediaSource {
    pub source_buffers: SourceBufferList,
    pub active_source_buffers: SourceBufferList,
    pub duration: f64,
    pub onsourceopen: EventHandler,
    pub onsourceended: EventHandler,
    pub onsourceclose: EventHandler,
    pub ready_state: String,
    pub handle: MediaSourceHandle,
    pub can_construct_in_dedicated_worker: bool,
}

#[derive(Debug, Clone, Default)]
pub struct MediaSourceHandle {
}

#[derive(Debug, Clone, Default)]
pub struct MediaStream {
    pub id: String,
    pub active: bool,
    pub onaddtrack: EventHandler,
    pub onremovetrack: EventHandler,
    pub onactive: EventHandler,
    pub oninactive: EventHandler,
}

#[derive(Debug, Clone, Default)]
pub struct MediaStreamAudioDestinationNode {
    pub stream: MediaStream,
}

#[derive(Debug, Clone, Default)]
pub struct MediaStreamAudioSourceNode {
    pub media_stream: MediaStream,
}

#[derive(Debug, Clone, Default)]
pub struct MediaStreamEvent {
    pub stream: MediaStream,
}

#[derive(Debug, Clone, Default)]
pub struct MediaStreamTrack {
    pub kind: String,
    pub id: String,
    pub label: String,
    pub enabled: bool,
    pub muted: bool,
    pub onmute: EventHandler,
    pub onunmute: EventHandler,
    pub ready_state: MediaStreamTrackState,
    pub onended: EventHandler,
    pub oncapturehandlechange: EventHandler,
    pub onconfigurationchange: EventHandler,
    pub content_hint: String,
}

#[derive(Debug, Clone, Default)]
pub struct MediaStreamTrackAudioStats {
    pub delivered_frames: u64,
    pub delivered_frames_duration: DOMHighResTimeStamp,
    pub total_frames: u64,
    pub total_frames_duration: DOMHighResTimeStamp,
    pub latency: DOMHighResTimeStamp,
    pub average_latency: DOMHighResTimeStamp,
    pub minimum_latency: DOMHighResTimeStamp,
    pub maximum_latency: DOMHighResTimeStamp,
}

#[derive(Debug, Clone, Default)]
pub struct MediaStreamTrackEvent {
    pub track: MediaStreamTrack,
}

#[derive(Debug, Clone, Default)]
pub struct MediaStreamTrackGenerator {
    pub writable: WritableStream,
}

#[derive(Debug, Clone, Default)]
pub struct MediaStreamTrackProcessor {
    pub readable: ReadableStream,
}

#[derive(Debug, Clone, Default)]
pub struct MediaStreamTrackVideoStats {
    pub delivered_frames: u64,
    pub discarded_frames: u64,
    pub total_frames: u64,
}

#[derive(Debug, Clone, Default)]
pub struct MemoryInfo {
    pub total_j_s_heap_size: u64,
    pub used_j_s_heap_size: u64,
    pub js_heap_size_limit: u64,
}

#[derive(Debug, Clone, Default)]
pub struct Mesh2DIndexBuffer {
}

#[derive(Debug, Clone, Default)]
pub struct Mesh2DUVBuffer {
}

#[derive(Debug, Clone, Default)]
pub struct Mesh2DVertexBuffer {
}

#[derive(Debug, Clone, Default)]
pub struct MessageChannel {
    pub port1: MessagePort,
    pub port2: MessagePort,
}

#[derive(Debug, Clone, Default)]
pub struct MessageEvent {
    pub origin: String,
    pub last_event_id: String,
    pub source: EventTarget,
    pub ports: Vec<MessagePort>,
    pub user_activation: UserActivation,
}

#[derive(Debug, Clone, Default)]
pub struct MessagePort {
    pub onmessage: EventHandler,
    pub onmessageerror: EventHandler,
    pub onclose: EventHandler,
}

#[derive(Debug, Clone, Default)]
pub struct Metadata {
    pub size: u64,
}

#[derive(Debug, Clone, Default)]
pub struct MimeType {
    pub type: String,
    pub suffixes: String,
    pub description: String,
    pub enabled_plugin: Plugin,
}

#[derive(Debug, Clone, Default)]
pub struct MimeTypeArray {
    pub length: u32,
}

#[derive(Debug, Clone, Default)]
pub struct ModelContext {
    pub ontoolchange: EventHandler,
}

#[derive(Debug, Clone, Default)]
pub struct ModelContextTesting {
    pub ontoolchange: EventHandler,
}

#[derive(Debug, Clone, Default)]
pub struct Mojo {
}

#[derive(Debug, Clone, Default)]
pub struct MojoHandle {
}

#[derive(Debug, Clone, Default)]
pub struct MojoInterfaceInterceptor {
    pub oninterfacerequest: EventHandler,
}

#[derive(Debug, Clone, Default)]
pub struct MojoInterfaceRequestEvent {
    pub handle: MojoHandle,
}

#[derive(Debug, Clone, Default)]
pub struct MojoWatcher {
}

#[derive(Debug, Clone, Default)]
pub struct MouseEvent {
    pub screen_x: f64,
    pub screen_y: f64,
    pub client_x: f64,
    pub client_y: f64,
    pub ctrl_key: bool,
    pub shift_key: bool,
    pub alt_key: bool,
    pub meta_key: bool,
    pub button: i16,
    pub buttons: u16,
    pub related_target: EventTarget,
    pub page_x: f64,
    pub page_y: f64,
    pub x: f64,
    pub y: f64,
    pub offset_x: f64,
    pub offset_y: f64,
    pub movement_x: i32,
    pub movement_y: i32,
    pub from_element: Node,
    pub to_element: Node,
    pub layer_x: i32,
    pub layer_y: i32,
}

#[derive(Debug, Clone, Default)]
pub struct MulticastController {
    pub joined_groups: Vec<String>,
}

#[derive(Debug, Clone, Default)]
pub struct MutationObserver {
}

#[derive(Debug, Clone, Default)]
pub struct MutationRecord {
    pub type: String,
    pub target: Node,
    pub added_nodes: NodeList,
    pub removed_nodes: NodeList,
    pub previous_sibling: Node,
    pub next_sibling: Node,
    pub attribute_name: String,
    pub attribute_namespace: String,
    pub old_value: String,
}

#[derive(Debug, Clone, Default)]
pub struct NADCAttributeTest {
    pub float64_value: f64,
}

#[derive(Debug, Clone, Default)]
pub struct NDEFMessage {
    pub records: Vec<NDEFRecord>,
}

#[derive(Debug, Clone, Default)]
pub struct NDEFReader {
    pub onreading: EventHandler,
    pub onreadingerror: EventHandler,
}

#[derive(Debug, Clone, Default)]
pub struct NDEFReadingEvent {
    pub serial_number: String,
    pub message: NDEFMessage,
}

#[derive(Debug, Clone, Default)]
pub struct NDEFRecord {
    pub record_type: String,
    pub media_type: String,
    pub id: String,
    pub encoding: String,
    pub lang: String,
}

#[derive(Debug, Clone, Default)]
pub struct NVShaderNoperspectiveInterpolation {
}

#[derive(Debug, Clone, Default)]
pub struct NamedNodeMap {
    pub length: u32,
}

#[derive(Debug, Clone, Default)]
pub struct NavigateEvent {
    pub navigation_type: NavigationType,
    pub destination: NavigationDestination,
    pub can_intercept: bool,
    pub user_initiated: bool,
    pub hash_change: bool,
    pub signal: AbortSignal,
    pub form_data: FormData,
    pub download_request: String,
    pub has_u_a_visual_transition: bool,
    pub source_element: Element,
}

#[derive(Debug, Clone, Default)]
pub struct Navigation {
    pub current_entry: NavigationHistoryEntry,
    pub transition: NavigationTransition,
    pub activation: NavigationActivation,
    pub can_go_back: bool,
    pub can_go_forward: bool,
    pub onnavigate: EventHandler,
    pub onnavigatesuccess: EventHandler,
    pub onnavigateerror: EventHandler,
    pub oncurrententrychange: EventHandler,
}

#[derive(Debug, Clone, Default)]
pub struct NavigationActivation {
    pub entry: NavigationHistoryEntry,
    pub from: NavigationHistoryEntry,
    pub navigation_type: NavigationType,
}

#[derive(Debug, Clone, Default)]
pub struct NavigationCurrentEntryChangeEvent {
    pub navigation_type: NavigationType,
    pub from: NavigationHistoryEntry,
}

#[derive(Debug, Clone, Default)]
pub struct NavigationDeferPageSwapController {
}

#[derive(Debug, Clone, Default)]
pub struct NavigationDestination {
    pub key: String,
    pub id: String,
    pub url: String,
    pub index: i64,
    pub same_document: bool,
}

#[derive(Debug, Clone, Default)]
pub struct NavigationHistoryEntry {
    pub key: String,
    pub id: String,
    pub url: String,
    pub index: i64,
    pub same_document: bool,
    pub ondispose: EventHandler,
}

#[derive(Debug, Clone, Default)]
pub struct NavigationPrecommitController {
}

#[derive(Debug, Clone, Default)]
pub struct NavigationPreloadManager {
}

#[derive(Debug, Clone, Default)]
pub struct NavigationTransition {
    pub navigation_type: NavigationType,
    pub from: NavigationHistoryEntry,
    pub to: NavigationDestination,
}

#[derive(Debug, Clone, Default)]
pub struct Navigator {
    pub max_touch_points: i32,
    pub vendor_sub: String,
    pub product_sub: String,
    pub vendor: String,
    pub cpu_performance: u16,
    pub scheduling: Scheduling,
    pub user_activation: UserActivation,
    pub geolocation: Geolocation,
    pub preferences: PreferenceManager,
    pub model_context: ModelContext,
    pub model_context_testing: ModelContextTesting,
    pub deprecated_run_ad_auction_enforces_k_anonymity: bool,
    pub protected_audience: ProtectedAudience,
    pub bluetooth: Bluetooth,
    pub clipboard: Clipboard,
    pub contacts: ContactsManager,
    pub credentials: CredentialsContainer,
    pub login: NavigatorLogin,
    pub ink: Ink,
    pub device_posture: DevicePosture,
    pub do_not_track: String,
    pub hid: HID,
    pub keyboard: Keyboard,
    pub locked_mode: LockedMode,
    pub managed: NavigatorManagedData,
    pub media_capabilities: MediaCapabilities,
    pub media_session: MediaSession,
    pub media_devices: MediaDevices,
    pub permissions: Permissions,
    pub presentation: Presentation,
    pub webkit_temporary_storage: DeprecatedStorageQuota,
    pub webkit_persistent_storage: DeprecatedStorageQuota,
    pub serial: Serial,
    pub service_worker: ServiceWorkerContainer,
    pub smart_card: SmartCardResourceManager,
    pub sub_apps: SubApps,
    pub virtual_keyboard: VirtualKeyboard,
    pub wake_lock: WakeLock,
    pub rtc: RTC,
    pub usb: USB,
    pub window_controls_overlay: WindowControlsOverlay,
    pub xr: XRSystem,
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
    pub storage_buckets: StorageBucketManager,
    pub locks: LockManager,
    pub ml: ML,
    pub connection: NetworkInformation,
    pub storage: StorageManager,
    pub gpu: GPU,
}

#[derive(Debug, Clone, Default)]
pub struct NavigatorLogin {
}

#[derive(Debug, Clone, Default)]
pub struct NavigatorManagedData {
    pub onmanagedconfigurationchange: EventHandler,
}

#[derive(Debug, Clone, Default)]
pub struct NavigatorUAData {
    pub brands: Vec<NavigatorUABrandVersion>,
    pub mobile: bool,
    pub platform: String,
}

#[derive(Debug, Clone, Default)]
pub struct NetworkInformation {
    pub type: ConnectionType,
    pub downlink_max: Megabit,
    pub onchange: EventHandler,
    pub ontypechange: EventHandler,
    pub effective_type: EffectiveConnectionType,
    pub rtt: Milliseconds,
    pub downlink: Megabit,
    pub save_data: bool,
}

#[derive(Debug, Clone, Default)]
pub struct Node {
    pub node_type: u16,
    pub node_name: String,
    pub base_u_r_i: String,
    pub is_connected: bool,
    pub owner_document: Document,
    pub parent_node: Node,
    pub parent_element: Element,
    pub child_nodes: NodeList,
    pub first_child: Node,
    pub last_child: Node,
    pub previous_sibling: Node,
    pub next_sibling: Node,
    pub node_value: String,
}

#[derive(Debug, Clone, Default)]
pub struct NodeIterator {
    pub root: Node,
    pub reference_node: Node,
    pub pointer_before_reference_node: bool,
    pub what_to_show: u32,
    pub filter: NodeFilter,
}

#[derive(Debug, Clone, Default)]
pub struct NodeList {
    pub length: u32,
}

#[derive(Debug, Clone, Default)]
pub struct NotRestoredReasonDetails {
    pub reason: String,
}

#[derive(Debug, Clone, Default)]
pub struct NotRestoredReasons {
    pub src: String,
    pub id: String,
    pub name: String,
    pub url: String,
    pub reasons: Vec<NotRestoredReasonDetails>,
    pub children: Vec<NotRestoredReasons>,
}

#[derive(Debug, Clone, Default)]
pub struct Notification {
    pub permission: NotificationPermission,
    pub max_actions: u32,
    pub onclick: EventHandler,
    pub onshow: EventHandler,
    pub onerror: EventHandler,
    pub onclose: EventHandler,
    pub title: String,
    pub dir: String,
    pub lang: String,
    pub body: String,
    pub tag: String,
    pub image: String,
    pub icon: String,
    pub badge: String,
    pub vibrate: Vec<u32>,
    pub timestamp: DOMTimeStamp,
    pub renotify: bool,
    pub silent: bool,
    pub require_interaction: bool,
    pub actions: Vec<NotificationAction>,
    pub show_trigger: TimestampTrigger,
    pub scenario: String,
}

#[derive(Debug, Clone, Default)]
pub struct NotificationEvent {
    pub notification: Notification,
    pub action: String,
    pub reply: String,
}

#[derive(Debug, Clone, Default)]
pub struct OESDrawBuffersIndexed {
}

#[derive(Debug, Clone, Default)]
pub struct OESElementIndexUint {
}

#[derive(Debug, Clone, Default)]
pub struct OESFboRenderMipmap {
}

#[derive(Debug, Clone, Default)]
pub struct OESSampleVariables {
}

#[derive(Debug, Clone, Default)]
pub struct OESShaderMultisampleInterpolation {
}

#[derive(Debug, Clone, Default)]
pub struct OESStandardDerivatives {
}

#[derive(Debug, Clone, Default)]
pub struct OESTextureFloat {
}

#[derive(Debug, Clone, Default)]
pub struct OESTextureFloatLinear {
}

#[derive(Debug, Clone, Default)]
pub struct OESTextureHalfFloat {
}

#[derive(Debug, Clone, Default)]
pub struct OESTextureHalfFloatLinear {
}

#[derive(Debug, Clone, Default)]
pub struct OESVertexArrayObject {
}

#[derive(Debug, Clone, Default)]
pub struct OTPCredential {
    pub code: String,
}

#[derive(Debug, Clone, Default)]
pub struct OVRMultiview2 {
}

#[derive(Debug, Clone, Default)]
pub struct Observable {
}

#[derive(Debug, Clone, Default)]
pub struct OfflineAudioCompletionEvent {
    pub rendered_buffer: AudioBuffer,
}

#[derive(Debug, Clone, Default)]
pub struct OfflineAudioContext {
    pub oncomplete: EventHandler,
    pub length: u32,
}

#[derive(Debug, Clone, Default)]
pub struct OffscreenCanvas {
    pub width: u32,
    pub height: u32,
    pub oncontextlost: EventHandler,
    pub oncontextrestored: EventHandler,
}

#[derive(Debug, Clone, Default)]
pub struct OffscreenCanvasRenderingContext2D {
    pub canvas: OffscreenCanvas,
    pub lang: String,
    pub font: String,
    pub text_align: CanvasTextAlign,
    pub text_baseline: CanvasTextBaseline,
    pub direction: CanvasDirection,
    pub font_kerning: CanvasFontKerning,
    pub font_stretch: CanvasFontStretch,
    pub font_variant_caps: CanvasFontVariantCaps,
    pub letter_spacing: String,
    pub text_rendering: CanvasTextRendering,
    pub word_spacing: String,
    pub global_alpha: f64,
    pub global_composite_operation: String,
    pub global_h_d_r_headroom: f64,
    pub image_smoothing_enabled: bool,
    pub image_smoothing_quality: ImageSmoothingQuality,
    pub shadow_offset_x: f64,
    pub shadow_offset_y: f64,
    pub shadow_blur: f64,
    pub shadow_color: String,
    pub line_width: f64,
    pub line_cap: String,
    pub line_join: String,
    pub miter_limit: f64,
    pub line_dash_offset: f64,
}

#[derive(Debug, Clone, Default)]
pub struct OpaqueRange {
}

#[derive(Debug, Clone, Default)]
pub struct OrientationSensor {
    pub quaternion: Vec<f64>,
}

#[derive(Debug, Clone, Default)]
pub struct Origin {
    pub opaque: bool,
}

#[derive(Debug, Clone, Default)]
pub struct OriginTrialsTest {
    pub normal_attribute: bool,
    pub static_attribute: bool,
    pub throwing_attribute: bool,
    pub unconditional_attribute: bool,
    pub static_unconditional_attribute: bool,
    pub secure_unconditional_attribute: bool,
    pub secure_static_unconditional_attribute: bool,
    pub secure_attribute: bool,
    pub secure_static_attribute: bool,
    pub deprecation_attribute: bool,
    pub implied_attribute: bool,
    pub invalid_o_s_attribute: bool,
    pub third_party_attribute: bool,
    pub normal_attribute_partial: bool,
    pub static_attribute_partial: bool,
    pub secure_attribute_partial: bool,
    pub secure_static_attribute_partial: bool,
}

#[derive(Debug, Clone, Default)]
pub struct OscillatorNode {
    pub type: OscillatorType,
    pub frequency: AudioParam,
    pub detune: AudioParam,
}

#[derive(Debug, Clone, Default)]
pub struct OverconstrainedError {
    pub constraint: String,
}

#[derive(Debug, Clone, Default)]
pub struct OverscrollEvent {
    pub overscroll_target: Element,
    pub overscrolling: bool,
}

#[derive(Debug, Clone, Default)]
pub struct PagePopupController {
}

#[derive(Debug, Clone, Default)]
pub struct PageRevealEvent {
    pub view_transition: ViewTransition,
}

#[derive(Debug, Clone, Default)]
pub struct PageSwapEvent {
    pub view_transition: ViewTransition,
    pub activation: NavigationActivation,
}

#[derive(Debug, Clone, Default)]
pub struct PageTransitionEvent {
    pub persisted: bool,
}

#[derive(Debug, Clone, Default)]
pub struct PaintRenderingContext2D {
    pub global_alpha: f64,
    pub global_composite_operation: String,
    pub global_h_d_r_headroom: f64,
    pub image_smoothing_enabled: bool,
    pub image_smoothing_quality: ImageSmoothingQuality,
    pub shadow_offset_x: f64,
    pub shadow_offset_y: f64,
    pub shadow_blur: f64,
    pub shadow_color: String,
    pub line_width: f64,
    pub line_cap: String,
    pub line_join: String,
    pub miter_limit: f64,
    pub line_dash_offset: f64,
}

#[derive(Debug, Clone, Default)]
pub struct PaintSize {
    pub width: f64,
    pub height: f64,
}

#[derive(Debug, Clone, Default)]
pub struct PaintWorkletGlobalScope {
    pub device_pixel_ratio: f64,
}

#[derive(Debug, Clone, Default)]
pub struct PannerNode {
    pub panning_model: PanningModelType,
    pub position_x: AudioParam,
    pub position_y: AudioParam,
    pub position_z: AudioParam,
    pub orientation_x: AudioParam,
    pub orientation_y: AudioParam,
    pub orientation_z: AudioParam,
    pub distance_model: DistanceModelType,
    pub ref_distance: f64,
    pub max_distance: f64,
    pub rolloff_factor: f64,
    pub cone_inner_angle: f64,
    pub cone_outer_angle: f64,
    pub cone_outer_gain: f64,
}

#[derive(Debug, Clone, Default)]
pub struct PasswordCredential {
    pub password: String,
    pub name: String,
    pub icon_u_r_l: String,
}

#[derive(Debug, Clone, Default)]
pub struct Path2D {
}

#[derive(Debug, Clone, Default)]
pub struct PaymentAddress {
    pub city: String,
    pub country: String,
    pub dependent_locality: String,
    pub organization: String,
    pub phone: String,
    pub postal_code: String,
    pub recipient: String,
    pub region: String,
    pub sorting_code: String,
    pub address_line: Vec<String>,
}

#[derive(Debug, Clone, Default)]
pub struct PaymentManager {
    pub user_hint: String,
}

#[derive(Debug, Clone, Default)]
pub struct PaymentMethodChangeEvent {
    pub method_name: String,
}

#[derive(Debug, Clone, Default)]
pub struct PaymentRequest {
    pub id: String,
    pub shipping_address: PaymentAddress,
    pub shipping_option: String,
    pub shipping_type: PaymentShippingType,
    pub onshippingaddresschange: EventHandler,
    pub onshippingoptionchange: EventHandler,
    pub onpaymentmethodchange: EventHandler,
}

#[derive(Debug, Clone, Default)]
pub struct PaymentRequestEvent {
    pub top_origin: String,
    pub payment_request_origin: String,
    pub payment_request_id: String,
    pub method_data: Vec<PaymentMethodData>,
    pub modifiers: Vec<PaymentDetailsModifier>,
    pub instrument_key: String,
    pub shipping_options: Vec<PaymentShippingOption>,
}

#[derive(Debug, Clone, Default)]
pub struct PaymentRequestUpdateEvent {
}

#[derive(Debug, Clone, Default)]
pub struct PaymentResponse {
    pub request_id: String,
    pub method_name: String,
    pub shipping_address: PaymentAddress,
    pub shipping_option: String,
    pub payer_name: String,
    pub payer_email: String,
    pub payer_phone: String,
    pub onpayerdetailchange: EventHandler,
}

#[derive(Debug, Clone, Default)]
pub struct Performance {
    pub time_origin: DOMHighResTimeStamp,
    pub onresourcetimingbufferfull: EventHandler,
    pub timing: PerformanceTiming,
    pub navigation: PerformanceNavigation,
    pub memory: MemoryInfo,
    pub event_counts: EventCounts,
    pub interaction_count: u64,
}

#[derive(Debug, Clone, Default)]
pub struct PerformanceContainerTiming {
    pub intersection_rect: DOMRectReadOnly,
    pub size: f64,
    pub root_element: Element,
    pub identifier: String,
    pub last_painted_element: Element,
    pub first_render_time: DOMHighResTimeStamp,
    pub paint_time: DOMHighResTimeStamp,
    pub presentation_time: DOMHighResTimeStamp,
}

#[derive(Debug, Clone, Default)]
pub struct PerformanceElementTiming {
    pub render_time: DOMHighResTimeStamp,
    pub load_time: DOMHighResTimeStamp,
    pub intersection_rect: DOMRectReadOnly,
    pub identifier: String,
    pub natural_width: u32,
    pub natural_height: u32,
    pub id: String,
    pub element: Element,
    pub url: String,
    pub paint_time: DOMHighResTimeStamp,
    pub presentation_time: DOMHighResTimeStamp,
}

#[derive(Debug, Clone, Default)]
pub struct PerformanceEntry {
    pub name: String,
    pub entry_type: String,
    pub start_time: DOMHighResTimeStamp,
    pub duration: DOMHighResTimeStamp,
    pub navigation_id: u64,
}

#[derive(Debug, Clone, Default)]
pub struct PerformanceEventTiming {
    pub processing_start: DOMHighResTimeStamp,
    pub processing_end: DOMHighResTimeStamp,
    pub cancelable: bool,
    pub target: Node,
    pub target_selector: String,
    pub interaction_id: u64,
}

#[derive(Debug, Clone, Default)]
pub struct PerformanceLongAnimationFrameTiming {
    pub render_start: DOMHighResTimeStamp,
    pub style_and_layout_start: DOMHighResTimeStamp,
    pub first_u_i_event_timestamp: DOMHighResTimeStamp,
    pub blocking_duration: DOMHighResTimeStamp,
    pub style_duration: DOMHighResTimeStamp,
    pub layout_duration: DOMHighResTimeStamp,
    pub scripts: Vec<PerformanceScriptTiming>,
    pub paint_time: DOMHighResTimeStamp,
    pub presentation_time: DOMHighResTimeStamp,
}

#[derive(Debug, Clone, Default)]
pub struct PerformanceLongTaskTiming {
    pub attribution: Vec<TaskAttributionTiming>,
}

#[derive(Debug, Clone, Default)]
pub struct PerformanceMark {
}

#[derive(Debug, Clone, Default)]
pub struct PerformanceMeasure {
}

#[derive(Debug, Clone, Default)]
pub struct PerformanceNavigation {
    pub type: u16,
    pub redirect_count: u16,
}

#[derive(Debug, Clone, Default)]
pub struct PerformanceNavigationTiming {
    pub unload_event_start: DOMHighResTimeStamp,
    pub unload_event_end: DOMHighResTimeStamp,
    pub dom_interactive: DOMHighResTimeStamp,
    pub dom_content_loaded_event_start: DOMHighResTimeStamp,
    pub dom_content_loaded_event_end: DOMHighResTimeStamp,
    pub dom_complete: DOMHighResTimeStamp,
    pub load_event_start: DOMHighResTimeStamp,
    pub load_event_end: DOMHighResTimeStamp,
    pub type: NavigationTimingType,
    pub redirect_count: u16,
    pub not_restored_reasons: NotRestoredReasons,
    pub confidence: PerformanceTimingConfidence,
    pub critical_c_h_restart: DOMHighResTimeStamp,
    pub activation_start: DOMHighResTimeStamp,
}

#[derive(Debug, Clone, Default)]
pub struct PerformanceObserver {
    pub supported_entry_types: Vec<String>,
}

#[derive(Debug, Clone, Default)]
pub struct PerformanceObserverEntryList {
}

#[derive(Debug, Clone, Default)]
pub struct PerformancePaintTiming {
    pub paint_time: DOMHighResTimeStamp,
    pub presentation_time: DOMHighResTimeStamp,
}

#[derive(Debug, Clone, Default)]
pub struct PerformanceResourceTiming {
    pub initiator_type: String,
    pub next_hop_protocol: String,
    pub delivery_type: String,
    pub worker_start: DOMHighResTimeStamp,
    pub worker_router_evaluation_start: DOMHighResTimeStamp,
    pub worker_cache_lookup_start: DOMHighResTimeStamp,
    pub worker_matched_source_type: String,
    pub worker_final_source_type: String,
    pub redirect_start: DOMHighResTimeStamp,
    pub redirect_end: DOMHighResTimeStamp,
    pub fetch_start: DOMHighResTimeStamp,
    pub domain_lookup_start: DOMHighResTimeStamp,
    pub domain_lookup_end: DOMHighResTimeStamp,
    pub connect_start: DOMHighResTimeStamp,
    pub connect_end: DOMHighResTimeStamp,
    pub secure_connection_start: DOMHighResTimeStamp,
    pub request_start: DOMHighResTimeStamp,
    pub response_start: DOMHighResTimeStamp,
    pub response_end: DOMHighResTimeStamp,
    pub transfer_size: u64,
    pub encoded_body_size: u64,
    pub decoded_body_size: u64,
    pub server_timing: Vec<PerformanceServerTiming>,
    pub render_blocking_status: RenderBlockingStatusType,
    pub response_status: i16,
    pub content_type: String,
    pub content_encoding: String,
    pub final_response_headers_start: DOMHighResTimeStamp,
    pub first_interim_response_start: DOMHighResTimeStamp,
    pub initiator_url: String,
}

#[derive(Debug, Clone, Default)]
pub struct PerformanceScriptTiming {
    pub invoker_type: ScriptInvokerType,
    pub invoker: String,
    pub window_attribution: ScriptWindowAttribution,
    pub execution_start: DOMHighResTimeStamp,
    pub forced_style_and_layout_duration: DOMHighResTimeStamp,
    pub forced_style_duration: DOMHighResTimeStamp,
    pub forced_layout_duration: DOMHighResTimeStamp,
    pub pause_duration: DOMHighResTimeStamp,
    pub window: Window,
    pub source_u_r_l: String,
    pub source_function_name: String,
    pub source_char_position: i64,
    pub source_line: i64,
    pub source_column: i64,
}

#[derive(Debug, Clone, Default)]
pub struct PerformanceServerTiming {
    pub name: String,
    pub duration: DOMHighResTimeStamp,
    pub description: String,
}

#[derive(Debug, Clone, Default)]
pub struct PerformanceTiming {
    pub navigation_start: u64,
    pub unload_event_start: u64,
    pub unload_event_end: u64,
    pub redirect_start: u64,
    pub redirect_end: u64,
    pub fetch_start: u64,
    pub domain_lookup_start: u64,
    pub domain_lookup_end: u64,
    pub connect_start: u64,
    pub connect_end: u64,
    pub secure_connection_start: u64,
    pub request_start: u64,
    pub response_start: u64,
    pub response_end: u64,
    pub dom_loading: u64,
    pub dom_interactive: u64,
    pub dom_content_loaded_event_start: u64,
    pub dom_content_loaded_event_end: u64,
    pub dom_complete: u64,
    pub load_event_start: u64,
    pub load_event_end: u64,
}

#[derive(Debug, Clone, Default)]
pub struct PerformanceTimingConfidence {
    pub randomized_trigger_rate: f64,
    pub value: PerformanceTimingConfidenceValue,
}

#[derive(Debug, Clone, Default)]
pub struct PeriodicSyncEvent {
    pub tag: String,
}

#[derive(Debug, Clone, Default)]
pub struct PeriodicSyncManager {
}

#[derive(Debug, Clone, Default)]
pub struct PeriodicWave {
}

#[derive(Debug, Clone, Default)]
pub struct PermissionStatus {
    pub name: String,
    pub state: PermissionState,
    pub onchange: EventHandler,
}

#[derive(Debug, Clone, Default)]
pub struct Permissions {
}

#[derive(Debug, Clone, Default)]
pub struct PermissionsPolicyViolationReportBody {
    pub feature_id: String,
    pub source_file: String,
    pub line_number: u32,
    pub column_number: u32,
    pub disposition: String,
    pub message: String,
    pub allow_attribute: String,
    pub src_attribute: String,
}

#[derive(Debug, Clone, Default)]
pub struct PictureInPictureEvent {
    pub picture_in_picture_window: PictureInPictureWindow,
}

#[derive(Debug, Clone, Default)]
pub struct PictureInPictureWindow {
    pub width: i32,
    pub height: i32,
    pub onresize: EventHandler,
}

#[derive(Debug, Clone, Default)]
pub struct Plugin {
    pub name: String,
    pub filename: String,
    pub description: String,
    pub length: u32,
}

#[derive(Debug, Clone, Default)]
pub struct PluginArray {
    pub length: u32,
}

#[derive(Debug, Clone, Default)]
pub struct PointerEvent {
    pub pointer_id: i32,
    pub width: f64,
    pub height: f64,
    pub pressure: f64,
    pub tilt_x: i32,
    pub tilt_y: i32,
    pub azimuth_angle: f64,
    pub altitude_angle: f64,
    pub tangential_pressure: f64,
    pub twist: i32,
    pub pointer_type: String,
    pub is_primary: bool,
    pub persistent_device_id: i32,
}

#[derive(Debug, Clone, Default)]
pub struct PopStateEvent {
    pub has_u_a_visual_transition: bool,
}

#[derive(Debug, Clone, Default)]
pub struct PreferenceManager {
    pub color_scheme: PreferenceObject,
    pub contrast: PreferenceObject,
    pub reduced_motion: PreferenceObject,
    pub reduced_transparency: PreferenceObject,
    pub reduced_data: PreferenceObject,
}

#[derive(Debug, Clone, Default)]
pub struct PreferenceObject {
    pub override: String,
    pub value: String,
    pub valid_values: Vec<String>,
    pub onchange: EventHandler,
}

#[derive(Debug, Clone, Default)]
pub struct PreloadData {
    pub url: String,
    pub as: String,
    pub crossorigin: CrossOriginMode,
    pub used: DOMHighResTimeStamp,
}

#[derive(Debug, Clone, Default)]
pub struct Presentation {
    pub default_request: PresentationRequest,
    pub receiver: PresentationReceiver,
}

#[derive(Debug, Clone, Default)]
pub struct PresentationAvailability {
    pub value: bool,
    pub onchange: EventHandler,
}

#[derive(Debug, Clone, Default)]
pub struct PresentationConnection {
    pub id: String,
    pub url: String,
    pub state: PresentationConnectionState,
    pub onconnect: EventHandler,
    pub onclose: EventHandler,
    pub onterminate: EventHandler,
    pub binary_type: BinaryType,
    pub onmessage: EventHandler,
}

#[derive(Debug, Clone, Default)]
pub struct PresentationConnectionAvailableEvent {
    pub connection: PresentationConnection,
}

#[derive(Debug, Clone, Default)]
pub struct PresentationConnectionCloseEvent {
    pub reason: PresentationConnectionCloseReason,
    pub message: String,
}

#[derive(Debug, Clone, Default)]
pub struct PresentationConnectionList {
    pub connections: Vec<PresentationConnection>,
    pub onconnectionavailable: EventHandler,
}

#[derive(Debug, Clone, Default)]
pub struct PresentationReceiver {
}

#[derive(Debug, Clone, Default)]
pub struct PresentationRequest {
    pub onconnectionavailable: EventHandler,
}

#[derive(Debug, Clone, Default)]
pub struct PressureObserver {
    pub known_sources: Vec<PressureSource>,
}

#[derive(Debug, Clone, Default)]
pub struct PressureRecord {
    pub source: PressureSource,
    pub state: PressureState,
    pub own_contribution_estimate: f64,
    pub time: DOMHighResTimeStamp,
}

#[derive(Debug, Clone, Default)]
pub struct PrivateAggregation {
}

#[derive(Debug, Clone, Default)]
pub struct ProcessingInstruction {
    pub target: String,
    pub sheet: StyleSheet,
}

#[derive(Debug, Clone, Default)]
pub struct Profiler {
    pub sample_interval: DOMHighResTimeStamp,
    pub stopped: bool,
}

#[derive(Debug, Clone, Default)]
pub struct ProgressEvent {
    pub length_computable: bool,
    pub loaded: f64,
    pub total: f64,
}

#[derive(Debug, Clone, Default)]
pub struct PromiseRejectionEvent {
}

#[derive(Debug, Clone, Default)]
pub struct Proofreader {
    pub include_correction_types: bool,
    pub include_correction_explanations: bool,
    pub expected_input_languages: Vec<String>,
    pub correction_explanation_language: String,
}

#[derive(Debug, Clone, Default)]
pub struct ProtectedAudience {
}

#[derive(Debug, Clone, Default)]
pub struct PublicKeyCredential {
    pub response: AuthenticatorResponse,
    pub authenticator_attachment: String,
}

#[derive(Debug, Clone, Default)]
pub struct PushEvent {
    pub data: PushMessageData,
}

#[derive(Debug, Clone, Default)]
pub struct PushManager {
    pub supported_content_encodings: Vec<String>,
}

#[derive(Debug, Clone, Default)]
pub struct PushMessageData {
}

#[derive(Debug, Clone, Default)]
pub struct PushSubscription {
    pub endpoint: String,
    pub expiration_time: DOMTimeStamp,
    pub options: PushSubscriptionOptions,
}

#[derive(Debug, Clone, Default)]
pub struct PushSubscriptionChangeEvent {
    pub new_subscription: PushSubscription,
    pub old_subscription: PushSubscription,
}

#[derive(Debug, Clone, Default)]
pub struct PushSubscriptionOptions {
    pub user_visible_only: bool,
}

#[derive(Debug, Clone, Default)]
pub struct QuotaExceededError {
    pub quota: f64,
    pub requested: f64,
}

#[derive(Debug, Clone, Default)]
pub struct RTC {
}

#[derive(Debug, Clone, Default)]
pub struct RTCCertificate {
    pub expires: DOMTimeStamp,
}

#[derive(Debug, Clone, Default)]
pub struct RTCDTMFSender {
    pub ontonechange: EventHandler,
    pub can_insert_d_t_m_f: bool,
    pub tone_buffer: String,
}

#[derive(Debug, Clone, Default)]
pub struct RTCDTMFToneChangeEvent {
    pub tone: String,
}

#[derive(Debug, Clone, Default)]
pub struct RTCDataChannel {
    pub label: String,
    pub ordered: bool,
    pub max_packet_life_time: u16,
    pub max_retransmits: u16,
    pub protocol: String,
    pub negotiated: bool,
    pub id: u16,
    pub ready_state: RTCDataChannelState,
    pub buffered_amount: u32,
    pub buffered_amount_low_threshold: u32,
    pub onopen: EventHandler,
    pub onbufferedamountlow: EventHandler,
    pub onerror: EventHandler,
    pub onclosing: EventHandler,
    pub onclose: EventHandler,
    pub onmessage: EventHandler,
    pub binary_type: BinaryType,
    pub priority: RTCPriorityType,
    pub reliable: bool,
}

#[derive(Debug, Clone, Default)]
pub struct RTCDataChannelEvent {
    pub channel: RTCDataChannel,
}

#[derive(Debug, Clone, Default)]
pub struct RTCDtlsTransport {
    pub ice_transport: RTCIceTransport,
    pub state: RTCDtlsTransportState,
    pub onstatechange: EventHandler,
    pub onerror: EventHandler,
}

#[derive(Debug, Clone, Default)]
pub struct RTCEncodedAudioFrame {
    pub timestamp: u32,
}

#[derive(Debug, Clone, Default)]
pub struct RTCEncodedVideoFrame {
    pub type: RTCEncodedVideoFrameType,
    pub timestamp: u32,
}

#[derive(Debug, Clone, Default)]
pub struct RTCError {
    pub error_detail: RTCErrorDetailType,
    pub sdp_line_number: i32,
    pub http_request_status_code: i32,
    pub sctp_cause_code: i32,
    pub received_alert: u32,
    pub sent_alert: u32,
}

#[derive(Debug, Clone, Default)]
pub struct RTCErrorEvent {
    pub error: RTCError,
}

#[derive(Debug, Clone, Default)]
pub struct RTCIceCandidate {
    pub candidate: String,
    pub sdp_mid: String,
    pub sdp_m_line_index: u16,
    pub foundation: String,
    pub component: RTCIceComponent,
    pub priority: u32,
    pub address: String,
    pub protocol: RTCIceProtocol,
    pub port: u16,
    pub type: RTCIceCandidateType,
    pub tcp_type: RTCIceTcpCandidateType,
    pub related_address: String,
    pub related_port: u16,
    pub username_fragment: String,
    pub relay_protocol: RTCIceServerTransportProtocol,
    pub url: String,
}

#[derive(Debug, Clone, Default)]
pub struct RTCIceTransport {
    pub role: RTCIceRole,
    pub state: RTCIceTransportState,
    pub gathering_state: RTCIceGatheringState,
    pub onstatechange: EventHandler,
    pub ongatheringstatechange: EventHandler,
    pub onselectedcandidatepairchange: EventHandler,
}

#[derive(Debug, Clone, Default)]
pub struct RTCPeerConnection {
    pub local_description: RTCSessionDescription,
    pub current_local_description: RTCSessionDescription,
    pub pending_local_description: RTCSessionDescription,
    pub remote_description: RTCSessionDescription,
    pub current_remote_description: RTCSessionDescription,
    pub pending_remote_description: RTCSessionDescription,
    pub signaling_state: RTCSignalingState,
    pub ice_gathering_state: RTCIceGatheringState,
    pub ice_connection_state: RTCIceConnectionState,
    pub connection_state: RTCPeerConnectionState,
    pub can_trickle_ice_candidates: bool,
    pub onnegotiationneeded: EventHandler,
    pub onicecandidate: EventHandler,
    pub onsignalingstatechange: EventHandler,
    pub oniceconnectionstatechange: EventHandler,
    pub onconnectionstatechange: EventHandler,
    pub onicegatheringstatechange: EventHandler,
    pub onicecandidateerror: EventHandler,
    pub ontrack: EventHandler,
    pub sctp: RTCSctpTransport,
    pub ondatachannel: EventHandler,
    pub onaddstream: EventHandler,
    pub onremovestream: EventHandler,
}

#[derive(Debug, Clone, Default)]
pub struct RTCPeerConnectionIceErrorEvent {
    pub address: String,
    pub port: u16,
    pub host_candidate: String,
    pub url: String,
    pub error_code: u16,
    pub error_text: String,
}

#[derive(Debug, Clone, Default)]
pub struct RTCPeerConnectionIceEvent {
    pub candidate: RTCIceCandidate,
}

#[derive(Debug, Clone, Default)]
pub struct RTCRtpReceiver {
    pub track: MediaStreamTrack,
    pub transport: RTCDtlsTransport,
    pub rtcp_transport: RTCDtlsTransport,
    pub playout_delay_hint: f64,
    pub jitter_buffer_target: f64,
    pub transform: RTCRtpScriptTransform,
}

#[derive(Debug, Clone, Default)]
pub struct RTCRtpScriptTransform {
}

#[derive(Debug, Clone, Default)]
pub struct RTCRtpScriptTransformer {
    pub readable: ReadableStream,
    pub writable: WritableStream,
}

#[derive(Debug, Clone, Default)]
pub struct RTCRtpSender {
    pub track: MediaStreamTrack,
    pub transport: RTCDtlsTransport,
    pub rtcp_transport: RTCDtlsTransport,
    pub dtmf: RTCDTMFSender,
    pub transform: RTCRtpScriptTransform,
}

#[derive(Debug, Clone, Default)]
pub struct RTCRtpTransceiver {
    pub mid: String,
    pub sender: RTCRtpSender,
    pub receiver: RTCRtpReceiver,
    pub stopped: bool,
    pub direction: RTCRtpTransceiverDirection,
    pub current_direction: RTCRtpTransceiverDirection,
}

#[derive(Debug, Clone, Default)]
pub struct RTCSctpTransport {
    pub transport: RTCDtlsTransport,
    pub state: RTCSctpTransportState,
    pub max_message_size: f64,
    pub max_channels: u16,
    pub onstatechange: EventHandler,
}

#[derive(Debug, Clone, Default)]
pub struct RTCSessionDescription {
    pub type: RTCSdpType,
    pub sdp: String,
}

#[derive(Debug, Clone, Default)]
pub struct RTCStatsReport {
}

#[derive(Debug, Clone, Default)]
pub struct RTCTrackEvent {
    pub receiver: RTCRtpReceiver,
    pub track: MediaStreamTrack,
    pub streams: Vec<MediaStream>,
    pub transceiver: RTCRtpTransceiver,
}

#[derive(Debug, Clone, Default)]
pub struct RTCTransformEvent {
    pub transformer: RTCRtpScriptTransformer,
}

#[derive(Debug, Clone, Default)]
pub struct RadioNodeList {
    pub value: String,
}

#[derive(Debug, Clone, Default)]
pub struct Range {
    pub common_ancestor_container: Node,
}

#[derive(Debug, Clone, Default)]
pub struct ReadableByteStreamController {
    pub byob_request: ReadableStreamBYOBRequest,
    pub desired_size: f64,
}

#[derive(Debug, Clone, Default)]
pub struct ReadableStream {
    pub locked: bool,
}

#[derive(Debug, Clone, Default)]
pub struct ReadableStreamBYOBReader {
}

#[derive(Debug, Clone, Default)]
pub struct ReadableStreamBYOBRequest {
}

#[derive(Debug, Clone, Default)]
pub struct ReadableStreamDefaultController {
    pub desired_size: f64,
}

#[derive(Debug, Clone, Default)]
pub struct ReadableStreamDefaultReader {
}

#[derive(Debug, Clone, Default)]
pub struct RecordTest {
}

#[derive(Debug, Clone, Default)]
pub struct RelativeOrientationSensor {
}

#[derive(Debug, Clone, Default)]
pub struct RemotePlayback {
    pub state: RemotePlaybackState,
    pub onconnecting: EventHandler,
    pub onconnect: EventHandler,
    pub ondisconnect: EventHandler,
}

#[derive(Debug, Clone, Default)]
pub struct Report {
    pub type: String,
    pub url: String,
    pub body: ReportBody,
}

#[derive(Debug, Clone, Default)]
pub struct ReportBody {
}

#[derive(Debug, Clone, Default)]
pub struct ReportingObserver {
}

#[derive(Debug, Clone, Default)]
pub struct Request {
    pub method: String,
    pub url: String,
    pub headers: Headers,
    pub destination: RequestDestination,
    pub referrer: String,
    pub referrer_policy: ReferrerPolicy,
    pub mode: RequestMode,
    pub credentials: RequestCredentials,
    pub cache: RequestCache,
    pub redirect: RequestRedirect,
    pub integrity: String,
    pub keepalive: bool,
    pub signal: AbortSignal,
    pub duplex: RequestDuplex,
    pub target_address_space: IPAddressSpace,
    pub is_history_navigation: bool,
    pub is_reload_navigation: bool,
    pub body: ReadableStream,
    pub body_used: bool,
}

#[derive(Debug, Clone, Default)]
pub struct ResizeObserver {
}

#[derive(Debug, Clone, Default)]
pub struct ResizeObserverEntry {
    pub target: Element,
    pub content_rect: DOMRectReadOnly,
    pub content_box_size: Vec<ResizeObserverSize>,
    pub border_box_size: Vec<ResizeObserverSize>,
    pub device_pixel_content_box_size: Vec<ResizeObserverSize>,
}

#[derive(Debug, Clone, Default)]
pub struct ResizeObserverSize {
    pub inline_size: f64,
    pub block_size: f64,
}

#[derive(Debug, Clone, Default)]
pub struct ResourceProgressEvent {
    pub url: String,
}

#[derive(Debug, Clone, Default)]
pub struct Response {
    pub type: ResponseType,
    pub url: String,
    pub redirected: bool,
    pub status: u16,
    pub ok: bool,
    pub status_text: String,
    pub headers: Headers,
    pub body: ReadableStream,
    pub body_used: bool,
}

#[derive(Debug, Clone, Default)]
pub struct RestrictionTarget {
}

#[derive(Debug, Clone, Default)]
pub struct Rewriter {
    pub shared_context: String,
    pub tone: RewriterTone,
    pub format: RewriterFormat,
    pub length: RewriterLength,
    pub expected_input_languages: Vec<String>,
    pub expected_context_languages: Vec<String>,
    pub output_language: String,
    pub input_quota: f64,
}

#[derive(Debug, Clone, Default)]
pub struct Route {
    pub pattern: URLPattern,
    pub matches: bool,
}

#[derive(Debug, Clone, Default)]
pub struct RouteEvent {
}

#[derive(Debug, Clone, Default)]
pub struct RouteMap {
}

#[derive(Debug, Clone, Default)]
pub struct RtcReceivedPacket {
    pub payload_byte_length: u32,
    pub receive_time: DOMHighResTimeStamp,
}

#[derive(Debug, Clone, Default)]
pub struct RtcTransport {
    pub onicecandidate: EventHandler,
    pub fingerprint_digest_algorithm: String,
    pub onwritablechange: EventHandler,
}

#[derive(Debug, Clone, Default)]
pub struct RtcTransportIceCandidate {
    pub username_fragment: String,
    pub password: String,
    pub address: String,
    pub port: u16,
    pub type: RTCIceCandidateType,
}

#[derive(Debug, Clone, Default)]
pub struct RtcTransportIceEvent {
    pub candidate: RtcTransportIceCandidate,
}

#[derive(Debug, Clone, Default)]
pub struct SVGAElement {
    pub target: SVGAnimatedString,
    pub download: String,
    pub ping: String,
    pub rel: String,
    pub rel_list: DOMTokenList,
    pub hreflang: String,
    pub type: String,
    pub referrer_policy: String,
    pub href: SVGAnimatedString,
    pub interest_for_element: Element,
}

#[derive(Debug, Clone, Default)]
pub struct SVGAngle {
    pub unit_type: u16,
    pub value: f64,
    pub value_in_specified_units: f64,
    pub value_as_string: String,
}

#[derive(Debug, Clone, Default)]
pub struct SVGAnimateElement {
}

#[derive(Debug, Clone, Default)]
pub struct SVGAnimateMotionElement {
}

#[derive(Debug, Clone, Default)]
pub struct SVGAnimateTransformElement {
}

#[derive(Debug, Clone, Default)]
pub struct SVGAnimatedAngle {
    pub base_val: SVGAngle,
    pub anim_val: SVGAngle,
}

#[derive(Debug, Clone, Default)]
pub struct SVGAnimatedBoolean {
    pub base_val: bool,
    pub anim_val: bool,
}

#[derive(Debug, Clone, Default)]
pub struct SVGAnimatedEnumeration {
    pub base_val: u16,
    pub anim_val: u16,
}

#[derive(Debug, Clone, Default)]
pub struct SVGAnimatedInteger {
    pub base_val: i32,
    pub anim_val: i32,
}

#[derive(Debug, Clone, Default)]
pub struct SVGAnimatedLength {
    pub base_val: SVGLength,
    pub anim_val: SVGLength,
}

#[derive(Debug, Clone, Default)]
pub struct SVGAnimatedLengthList {
    pub base_val: SVGLengthList,
    pub anim_val: SVGLengthList,
}

#[derive(Debug, Clone, Default)]
pub struct SVGAnimatedNumber {
    pub base_val: f64,
    pub anim_val: f64,
}

#[derive(Debug, Clone, Default)]
pub struct SVGAnimatedNumberList {
    pub base_val: SVGNumberList,
    pub anim_val: SVGNumberList,
}

#[derive(Debug, Clone, Default)]
pub struct SVGAnimatedPreserveAspectRatio {
    pub base_val: SVGPreserveAspectRatio,
    pub anim_val: SVGPreserveAspectRatio,
}

#[derive(Debug, Clone, Default)]
pub struct SVGAnimatedRect {
    pub base_val: SVGRect,
    pub anim_val: SVGRect,
}

#[derive(Debug, Clone, Default)]
pub struct SVGAnimatedString {
    pub anim_val: String,
}

#[derive(Debug, Clone, Default)]
pub struct SVGAnimatedTransformList {
    pub base_val: SVGTransformList,
    pub anim_val: SVGTransformList,
}

#[derive(Debug, Clone, Default)]
pub struct SVGAnimationElement {
    pub target_element: SVGElement,
    pub onbegin: EventHandler,
    pub onend: EventHandler,
    pub onrepeat: EventHandler,
    pub required_extensions: SVGStringList,
    pub system_language: SVGStringList,
}

#[derive(Debug, Clone, Default)]
pub struct SVGCircleElement {
    pub cx: SVGAnimatedLength,
    pub cy: SVGAnimatedLength,
    pub r: SVGAnimatedLength,
}

#[derive(Debug, Clone, Default)]
pub struct SVGClipPathElement {
    pub clip_path_units: SVGAnimatedEnumeration,
    pub transform: SVGAnimatedTransformList,
}

#[derive(Debug, Clone, Default)]
pub struct SVGComponentTransferFunctionElement {
    pub type: SVGAnimatedEnumeration,
    pub table_values: SVGAnimatedNumberList,
    pub slope: SVGAnimatedNumber,
    pub intercept: SVGAnimatedNumber,
    pub amplitude: SVGAnimatedNumber,
    pub exponent: SVGAnimatedNumber,
    pub offset: SVGAnimatedNumber,
}

#[derive(Debug, Clone, Default)]
pub struct SVGDefsElement {
}

#[derive(Debug, Clone, Default)]
pub struct SVGDescElement {
}

#[derive(Debug, Clone, Default)]
pub struct SVGElement {
    pub class_name: SVGAnimatedString,
    pub owner_s_v_g_element: SVGSVGElement,
    pub viewport_element: SVGElement,
    pub onabort: EventHandler,
    pub onbeforefilter: EventHandler,
    pub onbeforeinput: EventHandler,
    pub onbeforematch: EventHandler,
    pub onbeforetoggle: EventHandler,
    pub onblur: EventHandler,
    pub oncancel: EventHandler,
    pub oncanplay: EventHandler,
    pub oncanplaythrough: EventHandler,
    pub onchange: EventHandler,
    pub onclick: EventHandler,
    pub onclose: EventHandler,
    pub oncommand: EventHandler,
    pub oncomplete: EventHandler,
    pub oncontentvisibilityautostatechange: EventHandler,
    pub oncontextlost: EventHandler,
    pub oncontextmenu: EventHandler,
    pub oncontextrestored: EventHandler,
    pub oncuechange: EventHandler,
    pub ondblclick: EventHandler,
    pub ondrag: EventHandler,
    pub ondragend: EventHandler,
    pub ondragenter: EventHandler,
    pub ondragleave: EventHandler,
    pub ondragover: EventHandler,
    pub ondragstart: EventHandler,
    pub ondrop: EventHandler,
    pub ondurationchange: EventHandler,
    pub onemptied: EventHandler,
    pub onended: EventHandler,
    pub onerror: OnErrorEventHandler,
    pub onfocus: EventHandler,
    pub onformdata: EventHandler,
    pub oninput: EventHandler,
    pub oninvalid: EventHandler,
    pub onkeydown: EventHandler,
    pub onkeypress: EventHandler,
    pub onkeyup: EventHandler,
    pub onload: EventHandler,
    pub onloadeddata: EventHandler,
    pub onloadedmetadata: EventHandler,
    pub onloadstart: EventHandler,
    pub onmousedown: EventHandler,
    pub onmouseenter: EventHandler,
    pub onmouseleave: EventHandler,
    pub onmousemove: EventHandler,
    pub onmouseout: EventHandler,
    pub onmouseover: EventHandler,
    pub onmouseup: EventHandler,
    pub onmousewheel: EventHandler,
    pub onoverscrollcancel: EventHandler,
    pub onoverscrollchanging: EventHandler,
    pub onoverscrollend: EventHandler,
    pub onoverscrollstart: EventHandler,
    pub onpause: EventHandler,
    pub onplay: EventHandler,
    pub onplaying: EventHandler,
    pub onprogress: EventHandler,
    pub onratechange: EventHandler,
    pub onreset: EventHandler,
    pub onresize: EventHandler,
    pub onscroll: EventHandler,
    pub onscrollend: EventHandler,
    pub onsecuritypolicyviolation: EventHandler,
    pub onseeked: EventHandler,
    pub onseeking: EventHandler,
    pub onselect: EventHandler,
    pub onslotchange: EventHandler,
    pub onscrollsnapchange: EventHandler,
    pub onscrollsnapchanging: EventHandler,
    pub onstalled: EventHandler,
    pub onsubmit: EventHandler,
    pub onsuspend: EventHandler,
    pub ontimeupdate: EventHandler,
    pub ontoggle: EventHandler,
    pub onvolumechange: EventHandler,
    pub onwaiting: EventHandler,
    pub onwebkitanimationend: EventHandler,
    pub onwebkitanimationiteration: EventHandler,
    pub onwebkitanimationstart: EventHandler,
    pub onwebkittransitionend: EventHandler,
    pub onwheel: EventHandler,
    pub onauxclick: EventHandler,
    pub ongotpointercapture: EventHandler,
    pub onlostpointercapture: EventHandler,
    pub onpointerdown: EventHandler,
    pub onpointermove: EventHandler,
    pub onpointerrawupdate: EventHandler,
    pub onpointerup: EventHandler,
    pub onpointercancel: EventHandler,
    pub onpointerover: EventHandler,
    pub onpointerout: EventHandler,
    pub onpointerenter: EventHandler,
    pub onpointerleave: EventHandler,
    pub ontouchcancel: EventHandler,
    pub ontouchend: EventHandler,
    pub ontouchmove: EventHandler,
    pub ontouchstart: EventHandler,
    pub onselectstart: EventHandler,
    pub onselectionchange: EventHandler,
    pub onanimationcancel: EventHandler,
    pub onanimationend: EventHandler,
    pub onanimationiteration: EventHandler,
    pub onanimationstart: EventHandler,
    pub ontransitionrun: EventHandler,
    pub ontransitionstart: EventHandler,
    pub ontransitionend: EventHandler,
    pub ontransitioncancel: EventHandler,
    pub onbeforexrselect: EventHandler,
    pub oncopy: EventHandler,
    pub oncut: EventHandler,
    pub onpaste: EventHandler,
    pub dataset: DOMStringMap,
    pub nonce: String,
    pub autofocus: bool,
    pub tab_index: i32,
    pub focusgroup: String,
    pub style: CSSStyleDeclaration,
    pub attribute_style_map: StylePropertyMap,
}

#[derive(Debug, Clone, Default)]
pub struct SVGEllipseElement {
    pub cx: SVGAnimatedLength,
    pub cy: SVGAnimatedLength,
    pub rx: SVGAnimatedLength,
    pub ry: SVGAnimatedLength,
}

#[derive(Debug, Clone, Default)]
pub struct SVGFEBlendElement {
    pub in1: SVGAnimatedString,
    pub in2: SVGAnimatedString,
    pub mode: SVGAnimatedEnumeration,
    pub x: SVGAnimatedLength,
    pub y: SVGAnimatedLength,
    pub width: SVGAnimatedLength,
    pub height: SVGAnimatedLength,
    pub result: SVGAnimatedString,
}

#[derive(Debug, Clone, Default)]
pub struct SVGFEColorMatrixElement {
    pub in1: SVGAnimatedString,
    pub type: SVGAnimatedEnumeration,
    pub values: SVGAnimatedNumberList,
    pub x: SVGAnimatedLength,
    pub y: SVGAnimatedLength,
    pub width: SVGAnimatedLength,
    pub height: SVGAnimatedLength,
    pub result: SVGAnimatedString,
}

#[derive(Debug, Clone, Default)]
pub struct SVGFEComponentTransferElement {
    pub in1: SVGAnimatedString,
    pub x: SVGAnimatedLength,
    pub y: SVGAnimatedLength,
    pub width: SVGAnimatedLength,
    pub height: SVGAnimatedLength,
    pub result: SVGAnimatedString,
}

#[derive(Debug, Clone, Default)]
pub struct SVGFECompositeElement {
    pub in2: SVGAnimatedString,
    pub in1: SVGAnimatedString,
    pub operator: SVGAnimatedEnumeration,
    pub k1: SVGAnimatedNumber,
    pub k2: SVGAnimatedNumber,
    pub k3: SVGAnimatedNumber,
    pub k4: SVGAnimatedNumber,
    pub x: SVGAnimatedLength,
    pub y: SVGAnimatedLength,
    pub width: SVGAnimatedLength,
    pub height: SVGAnimatedLength,
    pub result: SVGAnimatedString,
}

#[derive(Debug, Clone, Default)]
pub struct SVGFEConvolveMatrixElement {
    pub in1: SVGAnimatedString,
    pub order_x: SVGAnimatedInteger,
    pub order_y: SVGAnimatedInteger,
    pub kernel_matrix: SVGAnimatedNumberList,
    pub divisor: SVGAnimatedNumber,
    pub bias: SVGAnimatedNumber,
    pub target_x: SVGAnimatedInteger,
    pub target_y: SVGAnimatedInteger,
    pub edge_mode: SVGAnimatedEnumeration,
    pub kernel_unit_length_x: SVGAnimatedNumber,
    pub kernel_unit_length_y: SVGAnimatedNumber,
    pub preserve_alpha: SVGAnimatedBoolean,
    pub x: SVGAnimatedLength,
    pub y: SVGAnimatedLength,
    pub width: SVGAnimatedLength,
    pub height: SVGAnimatedLength,
    pub result: SVGAnimatedString,
}

#[derive(Debug, Clone, Default)]
pub struct SVGFEDiffuseLightingElement {
    pub in1: SVGAnimatedString,
    pub surface_scale: SVGAnimatedNumber,
    pub diffuse_constant: SVGAnimatedNumber,
    pub kernel_unit_length_x: SVGAnimatedNumber,
    pub kernel_unit_length_y: SVGAnimatedNumber,
    pub x: SVGAnimatedLength,
    pub y: SVGAnimatedLength,
    pub width: SVGAnimatedLength,
    pub height: SVGAnimatedLength,
    pub result: SVGAnimatedString,
}

#[derive(Debug, Clone, Default)]
pub struct SVGFEDisplacementMapElement {
    pub in1: SVGAnimatedString,
    pub in2: SVGAnimatedString,
    pub scale: SVGAnimatedNumber,
    pub x_channel_selector: SVGAnimatedEnumeration,
    pub y_channel_selector: SVGAnimatedEnumeration,
    pub x: SVGAnimatedLength,
    pub y: SVGAnimatedLength,
    pub width: SVGAnimatedLength,
    pub height: SVGAnimatedLength,
    pub result: SVGAnimatedString,
}

#[derive(Debug, Clone, Default)]
pub struct SVGFEDistantLightElement {
    pub azimuth: SVGAnimatedNumber,
    pub elevation: SVGAnimatedNumber,
}

#[derive(Debug, Clone, Default)]
pub struct SVGFEDropShadowElement {
    pub in1: SVGAnimatedString,
    pub dx: SVGAnimatedNumber,
    pub dy: SVGAnimatedNumber,
    pub std_deviation_x: SVGAnimatedNumber,
    pub std_deviation_y: SVGAnimatedNumber,
    pub x: SVGAnimatedLength,
    pub y: SVGAnimatedLength,
    pub width: SVGAnimatedLength,
    pub height: SVGAnimatedLength,
    pub result: SVGAnimatedString,
}

#[derive(Debug, Clone, Default)]
pub struct SVGFEFloodElement {
    pub x: SVGAnimatedLength,
    pub y: SVGAnimatedLength,
    pub width: SVGAnimatedLength,
    pub height: SVGAnimatedLength,
    pub result: SVGAnimatedString,
}

#[derive(Debug, Clone, Default)]
pub struct SVGFEFuncAElement {
}

#[derive(Debug, Clone, Default)]
pub struct SVGFEFuncBElement {
}

#[derive(Debug, Clone, Default)]
pub struct SVGFEFuncGElement {
}

#[derive(Debug, Clone, Default)]
pub struct SVGFEFuncRElement {
}

#[derive(Debug, Clone, Default)]
pub struct SVGFEGaussianBlurElement {
    pub in1: SVGAnimatedString,
    pub std_deviation_x: SVGAnimatedNumber,
    pub std_deviation_y: SVGAnimatedNumber,
    pub x: SVGAnimatedLength,
    pub y: SVGAnimatedLength,
    pub width: SVGAnimatedLength,
    pub height: SVGAnimatedLength,
    pub result: SVGAnimatedString,
}

#[derive(Debug, Clone, Default)]
pub struct SVGFEImageElement {
    pub preserve_aspect_ratio: SVGAnimatedPreserveAspectRatio,
    pub x: SVGAnimatedLength,
    pub y: SVGAnimatedLength,
    pub width: SVGAnimatedLength,
    pub height: SVGAnimatedLength,
    pub result: SVGAnimatedString,
    pub href: SVGAnimatedString,
}

#[derive(Debug, Clone, Default)]
pub struct SVGFEMergeElement {
    pub x: SVGAnimatedLength,
    pub y: SVGAnimatedLength,
    pub width: SVGAnimatedLength,
    pub height: SVGAnimatedLength,
    pub result: SVGAnimatedString,
}

#[derive(Debug, Clone, Default)]
pub struct SVGFEMergeNodeElement {
    pub in1: SVGAnimatedString,
}

#[derive(Debug, Clone, Default)]
pub struct SVGFEMorphologyElement {
    pub in1: SVGAnimatedString,
    pub operator: SVGAnimatedEnumeration,
    pub radius_x: SVGAnimatedNumber,
    pub radius_y: SVGAnimatedNumber,
    pub x: SVGAnimatedLength,
    pub y: SVGAnimatedLength,
    pub width: SVGAnimatedLength,
    pub height: SVGAnimatedLength,
    pub result: SVGAnimatedString,
}

#[derive(Debug, Clone, Default)]
pub struct SVGFEOffsetElement {
    pub in1: SVGAnimatedString,
    pub dx: SVGAnimatedNumber,
    pub dy: SVGAnimatedNumber,
    pub x: SVGAnimatedLength,
    pub y: SVGAnimatedLength,
    pub width: SVGAnimatedLength,
    pub height: SVGAnimatedLength,
    pub result: SVGAnimatedString,
}

#[derive(Debug, Clone, Default)]
pub struct SVGFEPointLightElement {
    pub x: SVGAnimatedNumber,
    pub y: SVGAnimatedNumber,
    pub z: SVGAnimatedNumber,
}

#[derive(Debug, Clone, Default)]
pub struct SVGFESpecularLightingElement {
    pub in1: SVGAnimatedString,
    pub surface_scale: SVGAnimatedNumber,
    pub specular_constant: SVGAnimatedNumber,
    pub specular_exponent: SVGAnimatedNumber,
    pub kernel_unit_length_x: SVGAnimatedNumber,
    pub kernel_unit_length_y: SVGAnimatedNumber,
    pub x: SVGAnimatedLength,
    pub y: SVGAnimatedLength,
    pub width: SVGAnimatedLength,
    pub height: SVGAnimatedLength,
    pub result: SVGAnimatedString,
}

#[derive(Debug, Clone, Default)]
pub struct SVGFESpotLightElement {
    pub x: SVGAnimatedNumber,
    pub y: SVGAnimatedNumber,
    pub z: SVGAnimatedNumber,
    pub points_at_x: SVGAnimatedNumber,
    pub points_at_y: SVGAnimatedNumber,
    pub points_at_z: SVGAnimatedNumber,
    pub specular_exponent: SVGAnimatedNumber,
    pub limiting_cone_angle: SVGAnimatedNumber,
}

#[derive(Debug, Clone, Default)]
pub struct SVGFETileElement {
    pub in1: SVGAnimatedString,
    pub x: SVGAnimatedLength,
    pub y: SVGAnimatedLength,
    pub width: SVGAnimatedLength,
    pub height: SVGAnimatedLength,
    pub result: SVGAnimatedString,
}

#[derive(Debug, Clone, Default)]
pub struct SVGFETurbulenceElement {
    pub base_frequency_x: SVGAnimatedNumber,
    pub base_frequency_y: SVGAnimatedNumber,
    pub num_octaves: SVGAnimatedInteger,
    pub seed: SVGAnimatedNumber,
    pub stitch_tiles: SVGAnimatedEnumeration,
    pub type: SVGAnimatedEnumeration,
    pub x: SVGAnimatedLength,
    pub y: SVGAnimatedLength,
    pub width: SVGAnimatedLength,
    pub height: SVGAnimatedLength,
    pub result: SVGAnimatedString,
}

#[derive(Debug, Clone, Default)]
pub struct SVGFilterElement {
    pub filter_units: SVGAnimatedEnumeration,
    pub primitive_units: SVGAnimatedEnumeration,
    pub x: SVGAnimatedLength,
    pub y: SVGAnimatedLength,
    pub width: SVGAnimatedLength,
    pub height: SVGAnimatedLength,
    pub href: SVGAnimatedString,
}

#[derive(Debug, Clone, Default)]
pub struct SVGForeignObjectElement {
    pub x: SVGAnimatedLength,
    pub y: SVGAnimatedLength,
    pub width: SVGAnimatedLength,
    pub height: SVGAnimatedLength,
}

#[derive(Debug, Clone, Default)]
pub struct SVGGElement {
}

#[derive(Debug, Clone, Default)]
pub struct SVGGeometryElement {
    pub path_length: SVGAnimatedNumber,
}

#[derive(Debug, Clone, Default)]
pub struct SVGGradientElement {
    pub gradient_units: SVGAnimatedEnumeration,
    pub gradient_transform: SVGAnimatedTransformList,
    pub spread_method: SVGAnimatedEnumeration,
    pub href: SVGAnimatedString,
}

#[derive(Debug, Clone, Default)]
pub struct SVGGraphicsElement {
    pub transform: SVGAnimatedTransformList,
    pub nearest_viewport_element: SVGElement,
    pub farthest_viewport_element: SVGElement,
    pub required_extensions: SVGStringList,
    pub system_language: SVGStringList,
}

#[derive(Debug, Clone, Default)]
pub struct SVGImageElement {
    pub x: SVGAnimatedLength,
    pub y: SVGAnimatedLength,
    pub width: SVGAnimatedLength,
    pub height: SVGAnimatedLength,
    pub preserve_aspect_ratio: SVGAnimatedPreserveAspectRatio,
    pub decoding: String,
    pub cross_origin: String,
    pub href: SVGAnimatedString,
}

#[derive(Debug, Clone, Default)]
pub struct SVGLength {
    pub unit_type: u16,
    pub value: f64,
    pub value_in_specified_units: f64,
    pub value_as_string: String,
}

#[derive(Debug, Clone, Default)]
pub struct SVGLengthList {
    pub length: u32,
    pub number_of_items: u32,
}

#[derive(Debug, Clone, Default)]
pub struct SVGLineElement {
    pub x1: SVGAnimatedLength,
    pub y1: SVGAnimatedLength,
    pub x2: SVGAnimatedLength,
    pub y2: SVGAnimatedLength,
}

#[derive(Debug, Clone, Default)]
pub struct SVGLinearGradientElement {
    pub x1: SVGAnimatedLength,
    pub y1: SVGAnimatedLength,
    pub x2: SVGAnimatedLength,
    pub y2: SVGAnimatedLength,
}

#[derive(Debug, Clone, Default)]
pub struct SVGMPathElement {
    pub href: SVGAnimatedString,
}

#[derive(Debug, Clone, Default)]
pub struct SVGMarkerElement {
    pub ref_x: SVGAnimatedLength,
    pub ref_y: SVGAnimatedLength,
    pub marker_units: SVGAnimatedEnumeration,
    pub marker_width: SVGAnimatedLength,
    pub marker_height: SVGAnimatedLength,
    pub orient_type: SVGAnimatedEnumeration,
    pub orient_angle: SVGAnimatedAngle,
    pub view_box: SVGAnimatedRect,
    pub preserve_aspect_ratio: SVGAnimatedPreserveAspectRatio,
}

#[derive(Debug, Clone, Default)]
pub struct SVGMaskElement {
    pub mask_units: SVGAnimatedEnumeration,
    pub mask_content_units: SVGAnimatedEnumeration,
    pub x: SVGAnimatedLength,
    pub y: SVGAnimatedLength,
    pub width: SVGAnimatedLength,
    pub height: SVGAnimatedLength,
    pub required_extensions: SVGStringList,
    pub system_language: SVGStringList,
}

#[derive(Debug, Clone, Default)]
pub struct SVGMatrix {
    pub a: f64,
    pub b: f64,
    pub c: f64,
    pub d: f64,
    pub e: f64,
    pub f: f64,
}

#[derive(Debug, Clone, Default)]
pub struct SVGMetadataElement {
}

#[derive(Debug, Clone, Default)]
pub struct SVGNumber {
    pub value: f64,
}

#[derive(Debug, Clone, Default)]
pub struct SVGNumberList {
    pub length: u32,
    pub number_of_items: u32,
}

#[derive(Debug, Clone, Default)]
pub struct SVGPathElement {
}

#[derive(Debug, Clone, Default)]
pub struct SVGPatternElement {
    pub pattern_units: SVGAnimatedEnumeration,
    pub pattern_content_units: SVGAnimatedEnumeration,
    pub pattern_transform: SVGAnimatedTransformList,
    pub x: SVGAnimatedLength,
    pub y: SVGAnimatedLength,
    pub width: SVGAnimatedLength,
    pub height: SVGAnimatedLength,
    pub view_box: SVGAnimatedRect,
    pub preserve_aspect_ratio: SVGAnimatedPreserveAspectRatio,
    pub href: SVGAnimatedString,
    pub required_extensions: SVGStringList,
    pub system_language: SVGStringList,
}

#[derive(Debug, Clone, Default)]
pub struct SVGPoint {
    pub x: f64,
    pub y: f64,
}

#[derive(Debug, Clone, Default)]
pub struct SVGPointList {
    pub length: u32,
    pub number_of_items: u32,
}

#[derive(Debug, Clone, Default)]
pub struct SVGPolygonElement {
    pub points: SVGPointList,
    pub animated_points: SVGPointList,
}

#[derive(Debug, Clone, Default)]
pub struct SVGPolylineElement {
    pub points: SVGPointList,
    pub animated_points: SVGPointList,
}

#[derive(Debug, Clone, Default)]
pub struct SVGPreserveAspectRatio {
    pub align: u16,
    pub meet_or_slice: u16,
}

#[derive(Debug, Clone, Default)]
pub struct SVGRadialGradientElement {
    pub cx: SVGAnimatedLength,
    pub cy: SVGAnimatedLength,
    pub r: SVGAnimatedLength,
    pub fx: SVGAnimatedLength,
    pub fy: SVGAnimatedLength,
    pub fr: SVGAnimatedLength,
}

#[derive(Debug, Clone, Default)]
pub struct SVGRect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

#[derive(Debug, Clone, Default)]
pub struct SVGRectElement {
    pub x: SVGAnimatedLength,
    pub y: SVGAnimatedLength,
    pub width: SVGAnimatedLength,
    pub height: SVGAnimatedLength,
    pub rx: SVGAnimatedLength,
    pub ry: SVGAnimatedLength,
}

#[derive(Debug, Clone, Default)]
pub struct SVGSVGElement {
    pub x: SVGAnimatedLength,
    pub y: SVGAnimatedLength,
    pub width: SVGAnimatedLength,
    pub height: SVGAnimatedLength,
    pub current_scale: f64,
    pub current_translate: SVGPoint,
    pub view_box: SVGAnimatedRect,
    pub preserve_aspect_ratio: SVGAnimatedPreserveAspectRatio,
    pub zoom_and_pan: u16,
}

#[derive(Debug, Clone, Default)]
pub struct SVGScriptElement {
    pub type: String,
    pub async: bool,
    pub href: SVGAnimatedString,
}

#[derive(Debug, Clone, Default)]
pub struct SVGSetElement {
}

#[derive(Debug, Clone, Default)]
pub struct SVGStopElement {
    pub offset: SVGAnimatedNumber,
}

#[derive(Debug, Clone, Default)]
pub struct SVGStringList {
    pub length: u32,
    pub number_of_items: u32,
}

#[derive(Debug, Clone, Default)]
pub struct SVGStyleElement {
    pub type: String,
    pub media: String,
    pub title: String,
    pub sheet: StyleSheet,
    pub disabled: bool,
}

#[derive(Debug, Clone, Default)]
pub struct SVGSwitchElement {
}

#[derive(Debug, Clone, Default)]
pub struct SVGSymbolElement {
    pub view_box: SVGAnimatedRect,
    pub preserve_aspect_ratio: SVGAnimatedPreserveAspectRatio,
}

#[derive(Debug, Clone, Default)]
pub struct SVGTSpanElement {
}

#[derive(Debug, Clone, Default)]
pub struct SVGTextContentElement {
    pub text_length: SVGAnimatedLength,
    pub length_adjust: SVGAnimatedEnumeration,
}

#[derive(Debug, Clone, Default)]
pub struct SVGTextElement {
}

#[derive(Debug, Clone, Default)]
pub struct SVGTextPathElement {
    pub start_offset: SVGAnimatedLength,
    pub method: SVGAnimatedEnumeration,
    pub spacing: SVGAnimatedEnumeration,
    pub href: SVGAnimatedString,
}

#[derive(Debug, Clone, Default)]
pub struct SVGTextPositioningElement {
    pub x: SVGAnimatedLengthList,
    pub y: SVGAnimatedLengthList,
    pub dx: SVGAnimatedLengthList,
    pub dy: SVGAnimatedLengthList,
    pub rotate: SVGAnimatedNumberList,
}

#[derive(Debug, Clone, Default)]
pub struct SVGTitleElement {
}

#[derive(Debug, Clone, Default)]
pub struct SVGTransform {
    pub type: u16,
    pub matrix: SVGMatrix,
    pub angle: f64,
}

#[derive(Debug, Clone, Default)]
pub struct SVGTransformList {
    pub length: u32,
    pub number_of_items: u32,
}

#[derive(Debug, Clone, Default)]
pub struct SVGUnitTypes {
}

#[derive(Debug, Clone, Default)]
pub struct SVGUseElement {
    pub x: SVGAnimatedLength,
    pub y: SVGAnimatedLength,
    pub width: SVGAnimatedLength,
    pub height: SVGAnimatedLength,
    pub href: SVGAnimatedString,
}

#[derive(Debug, Clone, Default)]
pub struct SVGViewElement {
    pub view_box: SVGAnimatedRect,
    pub preserve_aspect_ratio: SVGAnimatedPreserveAspectRatio,
    pub zoom_and_pan: u16,
}

#[derive(Debug, Clone, Default)]
pub struct Sanitizer {
}

#[derive(Debug, Clone, Default)]
pub struct Scheduler {
    pub async_data: u32,
}

#[derive(Debug, Clone, Default)]
pub struct Scheduling {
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
    pub onchange: EventHandler,
    pub is_extended: bool,
    pub orientation: ScreenOrientation,
}

#[derive(Debug, Clone, Default)]
pub struct ScreenCaptureMediaStreamTrack {
}

#[derive(Debug, Clone, Default)]
pub struct ScreenDetailed {
    pub left: i32,
    pub top: i32,
    pub is_primary: bool,
    pub is_internal: bool,
    pub device_pixel_ratio: f64,
    pub label: String,
    pub hdr_headroom: f64,
    pub onhdrheadroomchange: EventHandler,
    pub high_dynamic_range_headroom: f64,
    pub red_primary_x: f64,
    pub red_primary_y: f64,
    pub green_primary_x: f64,
    pub green_primary_y: f64,
    pub blue_primary_x: f64,
    pub blue_primary_y: f64,
    pub white_point_x: f64,
    pub white_point_y: f64,
}

#[derive(Debug, Clone, Default)]
pub struct ScreenDetails {
    pub screens: Vec<ScreenDetailed>,
    pub current_screen: ScreenDetailed,
    pub onscreenschange: EventHandler,
    pub oncurrentscreenchange: EventHandler,
}

#[derive(Debug, Clone, Default)]
pub struct ScreenOrientation {
    pub angle: u16,
    pub type: OrientationType,
    pub onchange: EventHandler,
}

#[derive(Debug, Clone, Default)]
pub struct ScriptProcessorNode {
    pub onaudioprocess: EventHandler,
    pub buffer_size: i32,
}

#[derive(Debug, Clone, Default)]
pub struct ScrollTimeline {
    pub source: Element,
    pub axis: ScrollAxis,
}

#[derive(Debug, Clone, Default)]
pub struct SecurityPolicyViolationEvent {
    pub document_u_r_i: String,
    pub referrer: String,
    pub blocked_u_r_i: String,
    pub violated_directive: String,
    pub effective_directive: String,
    pub original_policy: String,
    pub disposition: SecurityPolicyViolationEventDisposition,
    pub source_file: String,
    pub status_code: u16,
    pub line_number: i32,
    pub column_number: i32,
    pub sample: String,
    pub eval_hash: String,
    pub url_hash: String,
}

#[derive(Debug, Clone, Default)]
pub struct Selection {
    pub anchor_node: Node,
    pub anchor_offset: u32,
    pub focus_node: Node,
    pub focus_offset: u32,
    pub is_collapsed: bool,
    pub range_count: u32,
    pub type: String,
    pub direction: String,
    pub base_node: Node,
    pub base_offset: u32,
    pub extent_node: Node,
    pub extent_offset: u32,
}

#[derive(Debug, Clone, Default)]
pub struct SelectorDirective {
}

#[derive(Debug, Clone, Default)]
pub struct Sensor {
    pub activated: bool,
    pub has_reading: bool,
    pub timestamp: DOMHighResTimeStamp,
    pub onerror: EventHandler,
    pub onreading: EventHandler,
    pub onactivate: EventHandler,
}

#[derive(Debug, Clone, Default)]
pub struct SensorErrorEvent {
    pub error: DOMException,
}

#[derive(Debug, Clone, Default)]
pub struct SequenceTest {
}

#[derive(Debug, Clone, Default)]
pub struct Serial {
    pub onconnect: EventHandler,
    pub ondisconnect: EventHandler,
}

#[derive(Debug, Clone, Default)]
pub struct SerialPort {
    pub onconnect: EventHandler,
    pub ondisconnect: EventHandler,
    pub connected: bool,
    pub readable: ReadableStream,
    pub writable: WritableStream,
}

#[derive(Debug, Clone, Default)]
pub struct ServiceWorker {
    pub script_u_r_l: String,
    pub state: ServiceWorkerState,
    pub onstatechange: EventHandler,
    pub onerror: EventHandler,
}

#[derive(Debug, Clone, Default)]
pub struct ServiceWorkerContainer {
    pub controller: ServiceWorker,
    pub oncontrollerchange: EventHandler,
    pub onmessage: EventHandler,
    pub onmessageerror: EventHandler,
}

#[derive(Debug, Clone, Default)]
pub struct ServiceWorkerGlobalScope {
    pub onbackgroundfetchsuccess: EventHandler,
    pub onbackgroundfetchfail: EventHandler,
    pub onbackgroundfetchabort: EventHandler,
    pub onbackgroundfetchclick: EventHandler,
    pub onsync: EventHandler,
    pub onperiodicsync: EventHandler,
    pub oncontentdelete: EventHandler,
    pub cookie_store: CookieStore,
    pub oncookiechange: EventHandler,
    pub onnotificationclick: EventHandler,
    pub onnotificationclose: EventHandler,
    pub onabortpayment: EventHandler,
    pub oncanmakepayment: EventHandler,
    pub onpaymentrequest: EventHandler,
    pub onpush: EventHandler,
    pub onpushsubscriptionchange: EventHandler,
    pub clients: Clients,
    pub registration: ServiceWorkerRegistration,
    pub service_worker: ServiceWorker,
    pub onactivate: EventHandler,
    pub onfetch: EventHandler,
    pub oninstall: EventHandler,
    pub onmessage: EventHandler,
    pub onmessageerror: EventHandler,
}

#[derive(Debug, Clone, Default)]
pub struct ServiceWorkerRegistration {
    pub background_fetch: BackgroundFetchManager,
    pub periodic_sync: PeriodicSyncManager,
    pub sync: SyncManager,
    pub index: ContentIndex,
    pub cookies: CookieStoreManager,
    pub payment_manager: PaymentManager,
    pub push_manager: PushManager,
    pub installing: ServiceWorker,
    pub waiting: ServiceWorker,
    pub active: ServiceWorker,
    pub navigation_preload: NavigationPreloadManager,
    pub scope: String,
    pub update_via_cache: ServiceWorkerUpdateViaCache,
    pub onupdatefound: EventHandler,
}

#[derive(Debug, Clone, Default)]
pub struct ShadowRealmGlobalScope {
    pub is_secure_context: bool,
}

#[derive(Debug, Clone, Default)]
pub struct ShadowRoot {
    pub mode: ShadowRootMode,
    pub host: Element,
    pub onslotchange: EventHandler,
    pub delegates_focus: bool,
    pub slot_assignment: SlotAssignmentMode,
    pub serializable: bool,
    pub clonable: bool,
    pub reference_target: String,
    pub active_element: Element,
    pub style_sheets: StyleSheetList,
    pub pointer_lock_element: Element,
    pub fullscreen_element: Element,
    pub picture_in_picture_element: Element,
    pub custom_element_registry: CustomElementRegistry,
}

#[derive(Debug, Clone, Default)]
pub struct SharedStorage {
    pub worklet: SharedStorageWorklet,
}

#[derive(Debug, Clone, Default)]
pub struct SharedStorageAppendMethod {
}

#[derive(Debug, Clone, Default)]
pub struct SharedStorageClearMethod {
}

#[derive(Debug, Clone, Default)]
pub struct SharedStorageDeleteMethod {
}

#[derive(Debug, Clone, Default)]
pub struct SharedStorageModifierMethod {
}

#[derive(Debug, Clone, Default)]
pub struct SharedStorageSetMethod {
}

#[derive(Debug, Clone, Default)]
pub struct SharedStorageWorklet {
}

#[derive(Debug, Clone, Default)]
pub struct SharedStorageWorkletGlobalScope {
    pub shared_storage: SharedStorage,
    pub private_aggregation: PrivateAggregation,
    pub crypto: Crypto,
    pub navigator: SharedStorageWorkletNavigator,
}

#[derive(Debug, Clone, Default)]
pub struct SharedStorageWorkletNavigator {
    pub locks: LockManager,
}

#[derive(Debug, Clone, Default)]
pub struct SharedWorker {
    pub port: MessagePort,
    pub onerror: EventHandler,
}

#[derive(Debug, Clone, Default)]
pub struct SharedWorkerGlobalScope {
    pub name: String,
    pub onconnect: EventHandler,
}

#[derive(Debug, Clone, Default)]
pub struct SmartCardConnection {
}

#[derive(Debug, Clone, Default)]
pub struct SmartCardContext {
}

#[derive(Debug, Clone, Default)]
pub struct SmartCardError {
    pub response_code: SmartCardResponseCode,
}

#[derive(Debug, Clone, Default)]
pub struct SmartCardResourceManager {
}

#[derive(Debug, Clone, Default)]
pub struct SnapEvent {
    pub snap_target_block: Node,
    pub snap_target_inline: Node,
}

#[derive(Debug, Clone, Default)]
pub struct SoftNavigationEntry {
    pub navigation_type: NavigationType,
    pub interaction_id: u64,
    pub largest_interaction_contentful_paint: InteractionContentfulPaint,
    pub paint_time: DOMHighResTimeStamp,
    pub presentation_time: DOMHighResTimeStamp,
}

#[derive(Debug, Clone, Default)]
pub struct SourceBuffer {
    pub mode: AppendMode,
    pub updating: bool,
    pub buffered: TimeRanges,
    pub timestamp_offset: f64,
    pub audio_tracks: AudioTrackList,
    pub video_tracks: VideoTrackList,
    pub append_window_start: f64,
    pub append_window_end: f64,
    pub onupdatestart: EventHandler,
    pub onupdate: EventHandler,
    pub onupdateend: EventHandler,
    pub onerror: EventHandler,
    pub onabort: EventHandler,
    pub track_defaults: TrackDefaultList,
}

#[derive(Debug, Clone, Default)]
pub struct SourceBufferList {
    pub length: u32,
    pub onaddsourcebuffer: EventHandler,
    pub onremovesourcebuffer: EventHandler,
}

#[derive(Debug, Clone, Default)]
pub struct SpeculationData {
    pub preloads: Vec<PreloadData>,
}

#[derive(Debug, Clone, Default)]
pub struct SpeechGrammar {
    pub src: String,
    pub weight: f64,
}

#[derive(Debug, Clone, Default)]
pub struct SpeechGrammarList {
    pub length: u32,
}

#[derive(Debug, Clone, Default)]
pub struct SpeechRecognition {
    pub grammars: SpeechGrammarList,
    pub lang: String,
    pub continuous: bool,
    pub interim_results: bool,
    pub max_alternatives: u32,
    pub quality: SpeechRecognitionQuality,
    pub process_locally: bool,
    pub onaudiostart: EventHandler,
    pub onsoundstart: EventHandler,
    pub onspeechstart: EventHandler,
    pub onspeechend: EventHandler,
    pub onsoundend: EventHandler,
    pub onaudioend: EventHandler,
    pub onresult: EventHandler,
    pub onnomatch: EventHandler,
    pub onerror: EventHandler,
    pub onstart: EventHandler,
    pub onend: EventHandler,
}

#[derive(Debug, Clone, Default)]
pub struct SpeechRecognitionAlternative {
    pub transcript: String,
    pub confidence: f64,
}

#[derive(Debug, Clone, Default)]
pub struct SpeechRecognitionErrorEvent {
    pub error: String,
    pub message: String,
}

#[derive(Debug, Clone, Default)]
pub struct SpeechRecognitionEvent {
    pub result_index: u32,
    pub results: SpeechRecognitionResultList,
}

#[derive(Debug, Clone, Default)]
pub struct SpeechRecognitionPhrase {
    pub phrase: String,
    pub boost: f64,
}

#[derive(Debug, Clone, Default)]
pub struct SpeechRecognitionResult {
    pub length: u32,
    pub is_final: bool,
}

#[derive(Debug, Clone, Default)]
pub struct SpeechRecognitionResultList {
    pub length: u32,
}

#[derive(Debug, Clone, Default)]
pub struct SpeechSynthesis {
    pub pending: bool,
    pub speaking: bool,
    pub paused: bool,
    pub onvoiceschanged: EventHandler,
}

#[derive(Debug, Clone, Default)]
pub struct SpeechSynthesisErrorEvent {
    pub error: SpeechSynthesisErrorCode,
}

#[derive(Debug, Clone, Default)]
pub struct SpeechSynthesisEvent {
    pub utterance: SpeechSynthesisUtterance,
    pub char_index: u32,
    pub char_length: u32,
    pub elapsed_time: f64,
    pub name: String,
}

#[derive(Debug, Clone, Default)]
pub struct SpeechSynthesisUtterance {
    pub text: String,
    pub lang: String,
    pub voice: SpeechSynthesisVoice,
    pub volume: f64,
    pub rate: f64,
    pub pitch: f64,
    pub onstart: EventHandler,
    pub onend: EventHandler,
    pub onerror: EventHandler,
    pub onpause: EventHandler,
    pub onresume: EventHandler,
    pub onmark: EventHandler,
    pub onboundary: EventHandler,
}

#[derive(Debug, Clone, Default)]
pub struct SpeechSynthesisVoice {
    pub voice_u_r_i: String,
    pub name: String,
    pub lang: String,
    pub local_service: bool,
    pub default: bool,
}

#[derive(Debug, Clone, Default)]
pub struct SpellCheckCustomDictionary {
}

#[derive(Debug, Clone, Default)]
pub struct StaticRange {
}

#[derive(Debug, Clone, Default)]
pub struct StaticSelection {
    pub anchor_node: Node,
    pub anchor_offset: u32,
    pub focus_node: Node,
    pub focus_offset: u32,
    pub is_collapsed: bool,
}

#[derive(Debug, Clone, Default)]
pub struct StereoPannerNode {
    pub pan: AudioParam,
}

#[derive(Debug, Clone, Default)]
pub struct Storage {
    pub length: u32,
}

#[derive(Debug, Clone, Default)]
pub struct StorageAccessHandle {
    pub session_storage: Storage,
    pub local_storage: Storage,
    pub indexed_d_b: IDBFactory,
    pub locks: LockManager,
    pub caches: CacheStorage,
}

#[derive(Debug, Clone, Default)]
pub struct StorageBucket {
    pub name: String,
    pub indexed_d_b: IDBFactory,
    pub locks: LockManager,
    pub caches: CacheStorage,
}

#[derive(Debug, Clone, Default)]
pub struct StorageBucketManager {
}

#[derive(Debug, Clone, Default)]
pub struct StorageEvent {
    pub key: String,
    pub old_value: String,
    pub new_value: String,
    pub url: String,
    pub storage_area: Storage,
}

#[derive(Debug, Clone, Default)]
pub struct StorageManager {
}

#[derive(Debug, Clone, Default)]
pub struct StyleMedia {
    pub type: String,
}

#[derive(Debug, Clone, Default)]
pub struct StylePropertyMap {
}

#[derive(Debug, Clone, Default)]
pub struct StylePropertyMapReadOnly {
    pub size: u32,
}

#[derive(Debug, Clone, Default)]
pub struct StyleSheet {
    pub type: String,
    pub href: String,
    pub owner_node: Node,
    pub parent_style_sheet: StyleSheet,
    pub title: String,
    pub media: MediaList,
    pub disabled: bool,
}

#[derive(Debug, Clone, Default)]
pub struct StyleSheetList {
    pub length: u32,
}

#[derive(Debug, Clone, Default)]
pub struct SubApps {
}

#[derive(Debug, Clone, Default)]
pub struct SubmitEvent {
    pub submitter: HTMLElement,
    pub agent_invoked: bool,
}

#[derive(Debug, Clone, Default)]
pub struct Subscriber {
    pub active: bool,
    pub signal: AbortSignal,
}

#[derive(Debug, Clone, Default)]
pub struct SubtleCrypto {
}

#[derive(Debug, Clone, Default)]
pub struct Summarizer {
    pub shared_context: String,
    pub type: SummarizerType,
    pub format: SummarizerFormat,
    pub length: SummarizerLength,
    pub expected_input_languages: Vec<String>,
    pub expected_context_languages: Vec<String>,
    pub output_language: String,
    pub input_quota: f64,
}

#[derive(Debug, Clone, Default)]
pub struct SyncEvent {
    pub tag: String,
    pub last_chance: bool,
}

#[derive(Debug, Clone, Default)]
pub struct SyncManager {
}

#[derive(Debug, Clone, Default)]
pub struct TCPServerSocket {
}

#[derive(Debug, Clone, Default)]
pub struct TCPSocket {
}

#[derive(Debug, Clone, Default)]
pub struct TaskAttributionTiming {
    pub container_type: String,
    pub container_src: String,
    pub container_id: String,
    pub container_name: String,
}

#[derive(Debug, Clone, Default)]
pub struct TaskController {
}

#[derive(Debug, Clone, Default)]
pub struct TaskPriorityChangeEvent {
    pub previous_priority: TaskPriority,
}

#[derive(Debug, Clone, Default)]
pub struct TaskSignal {
    pub priority: TaskPriority,
    pub onprioritychange: EventHandler,
}

#[derive(Debug, Clone, Default)]
pub struct TestReportBody {
    pub message: String,
}

#[derive(Debug, Clone, Default)]
pub struct Text {
    pub whole_text: String,
    pub assigned_slot: HTMLSlotElement,
}

#[derive(Debug, Clone, Default)]
pub struct TextCluster {
    pub x: f64,
    pub y: f64,
    pub start: u32,
    pub end: u32,
    pub align: CanvasTextAlign,
    pub baseline: CanvasTextBaseline,
}

#[derive(Debug, Clone, Default)]
pub struct TextDecoder {
    pub encoding: String,
    pub fatal: bool,
    pub ignore_b_o_m: bool,
}

#[derive(Debug, Clone, Default)]
pub struct TextDecoderStream {
    pub encoding: String,
    pub fatal: bool,
    pub ignore_b_o_m: bool,
    pub readable: ReadableStream,
    pub writable: WritableStream,
}

#[derive(Debug, Clone, Default)]
pub struct TextDetector {
}

#[derive(Debug, Clone, Default)]
pub struct TextDirective {
    pub prefix: String,
    pub text_start: String,
    pub text_end: String,
    pub suffix: String,
}

#[derive(Debug, Clone, Default)]
pub struct TextEncoder {
    pub encoding: String,
}

#[derive(Debug, Clone, Default)]
pub struct TextEncoderStream {
    pub encoding: String,
    pub readable: ReadableStream,
    pub writable: WritableStream,
}

#[derive(Debug, Clone, Default)]
pub struct TextEvent {
    pub data: String,
}

#[derive(Debug, Clone, Default)]
pub struct TextFormat {
    pub range_start: u32,
    pub range_end: u32,
    pub underline_style: UnderlineStyle,
    pub underline_thickness: UnderlineThickness,
}

#[derive(Debug, Clone, Default)]
pub struct TextFormatUpdateEvent {
}

#[derive(Debug, Clone, Default)]
pub struct TextMetrics {
    pub width: f64,
    pub actual_bounding_box_left: f64,
    pub actual_bounding_box_right: f64,
    pub font_bounding_box_ascent: f64,
    pub font_bounding_box_descent: f64,
    pub actual_bounding_box_ascent: f64,
    pub actual_bounding_box_descent: f64,
    pub hanging_baseline: f64,
    pub alphabetic_baseline: f64,
    pub ideographic_baseline: f64,
    pub em_height_ascent: f64,
    pub em_height_descent: f64,
}

#[derive(Debug, Clone, Default)]
pub struct TextTrack {
    pub kind: TextTrackKind,
    pub label: String,
    pub language: String,
    pub id: String,
    pub mode: TextTrackMode,
    pub cues: TextTrackCueList,
    pub active_cues: TextTrackCueList,
    pub oncuechange: EventHandler,
}

#[derive(Debug, Clone, Default)]
pub struct TextTrackCue {
    pub track: TextTrack,
    pub id: String,
    pub start_time: f64,
    pub end_time: f64,
    pub pause_on_exit: bool,
    pub onenter: EventHandler,
    pub onexit: EventHandler,
}

#[derive(Debug, Clone, Default)]
pub struct TextTrackCueList {
    pub length: u32,
}

#[derive(Debug, Clone, Default)]
pub struct TextTrackList {
    pub length: u32,
    pub onchange: EventHandler,
    pub onaddtrack: EventHandler,
    pub onremovetrack: EventHandler,
}

#[derive(Debug, Clone, Default)]
pub struct TextUpdateEvent {
    pub update_range_start: u32,
    pub update_range_end: u32,
    pub text: String,
    pub selection_start: u32,
    pub selection_end: u32,
}

#[derive(Debug, Clone, Default)]
pub struct TimeRanges {
    pub length: u32,
}

#[derive(Debug, Clone, Default)]
pub struct TimelineTrigger {
    pub ranges: TimelineTriggerRangeList,
}

#[derive(Debug, Clone, Default)]
pub struct TimelineTriggerRange {
    pub timeline: AnimationTimeline,
}

#[derive(Debug, Clone, Default)]
pub struct TimelineTriggerRangeList {
    pub length: u32,
}

#[derive(Debug, Clone, Default)]
pub struct TimestampTrigger {
    pub timestamp: DOMTimeStamp,
}

#[derive(Debug, Clone, Default)]
pub struct ToggleEvent {
    pub old_state: String,
    pub new_state: String,
    pub source: Element,
}

#[derive(Debug, Clone, Default)]
pub struct Touch {
    pub identifier: i32,
    pub target: EventTarget,
    pub screen_x: f64,
    pub screen_y: f64,
    pub client_x: f64,
    pub client_y: f64,
    pub page_x: f64,
    pub page_y: f64,
    pub radius_x: f64,
    pub radius_y: f64,
    pub rotation_angle: f64,
    pub force: f64,
}

#[derive(Debug, Clone, Default)]
pub struct TouchEvent {
    pub touches: TouchList,
    pub target_touches: TouchList,
    pub changed_touches: TouchList,
    pub alt_key: bool,
    pub meta_key: bool,
    pub ctrl_key: bool,
    pub shift_key: bool,
}

#[derive(Debug, Clone, Default)]
pub struct TouchList {
    pub length: u32,
}

#[derive(Debug, Clone, Default)]
pub struct TrackDefault {
    pub type: TrackDefaultType,
    pub byte_stream_track_i_d: String,
    pub language: String,
    pub label: String,
}

#[derive(Debug, Clone, Default)]
pub struct TrackDefaultList {
    pub length: u32,
}

#[derive(Debug, Clone, Default)]
pub struct TrackEvent {
}

#[derive(Debug, Clone, Default)]
pub struct TransformStream {
    pub readable: ReadableStream,
    pub writable: WritableStream,
}

#[derive(Debug, Clone, Default)]
pub struct TransformStreamDefaultController {
    pub desired_size: f64,
}

#[derive(Debug, Clone, Default)]
pub struct TransitionEvent {
    pub property_name: String,
    pub elapsed_time: f64,
    pub pseudo_element: String,
    pub pseudo_target: CSSPseudoElement,
}

#[derive(Debug, Clone, Default)]
pub struct Translator {
    pub input_quota: f64,
    pub source_language: String,
    pub target_language: String,
}

#[derive(Debug, Clone, Default)]
pub struct TreeWalker {
    pub root: Node,
    pub what_to_show: u32,
    pub filter: NodeFilter,
    pub current_node: Node,
}

#[derive(Debug, Clone, Default)]
pub struct TrustedHTML {
}

#[derive(Debug, Clone, Default)]
pub struct TrustedParserOptions {
    pub run_scripts: bool,
}

#[derive(Debug, Clone, Default)]
pub struct TrustedScript {
}

#[derive(Debug, Clone, Default)]
pub struct TrustedScriptURL {
}

#[derive(Debug, Clone, Default)]
pub struct TrustedTypePolicy {
    pub name: String,
}

#[derive(Debug, Clone, Default)]
pub struct TrustedTypePolicyFactory {
    pub empty_h_t_m_l: TrustedHTML,
    pub empty_script: TrustedScript,
    pub default_policy: TrustedTypePolicy,
}

#[derive(Debug, Clone, Default)]
pub struct TypeConversions {
    pub test_long: i32,
    pub test_enforce_range_long: i32,
    pub test_unsigned_long: u32,
    pub test_enforce_range_unsigned_long: u32,
    pub test_long_long: i64,
    pub test_enforce_range_long_long: i64,
    pub test_clamp_long_long: i64,
    pub test_unsigned_long_long: u64,
    pub test_enforce_range_unsigned_long_long: u64,
    pub test_clamp_unsigned_long_long: u64,
    pub test_short: i16,
    pub test_enforce_range_short: i16,
    pub test_unsigned_short: u16,
    pub test_enforce_range_unsigned_short: u16,
    pub test_byte_string: String,
    pub test_u_s_v_string: String,
    pub test_u_s_v_string_or_null: String,
}

#[derive(Debug, Clone, Default)]
pub struct UDPSocket {
}

#[derive(Debug, Clone, Default)]
pub struct UIEvent {
    pub view: Window,
    pub detail: i32,
    pub source_capabilities: InputDeviceCapabilities,
    pub which: u32,
    pub pseudo_target: CSSPseudoElement,
}

#[derive(Debug, Clone, Default)]
pub struct URL {
    pub href: String,
    pub origin: String,
    pub protocol: String,
    pub username: String,
    pub password: String,
    pub host: String,
    pub hostname: String,
    pub port: String,
    pub pathname: String,
    pub search: String,
    pub search_params: URLSearchParams,
    pub hash: String,
}

#[derive(Debug, Clone, Default)]
pub struct URLPattern {
    pub protocol: String,
    pub username: String,
    pub password: String,
    pub hostname: String,
    pub port: String,
    pub pathname: String,
    pub search: String,
    pub hash: String,
    pub has_reg_exp_groups: bool,
}

#[derive(Debug, Clone, Default)]
pub struct URLSearchParams {
    pub size: u32,
}

#[derive(Debug, Clone, Default)]
pub struct USB {
    pub onconnect: EventHandler,
    pub ondisconnect: EventHandler,
}

#[derive(Debug, Clone, Default)]
pub struct USBAlternateInterface {
    pub interface_name: String,
    pub endpoints: Vec<USBEndpoint>,
}

#[derive(Debug, Clone, Default)]
pub struct USBConfiguration {
    pub configuration_name: String,
    pub interfaces: Vec<USBInterface>,
}

#[derive(Debug, Clone, Default)]
pub struct USBConnectionEvent {
    pub device: USBDevice,
}

#[derive(Debug, Clone, Default)]
pub struct USBDevice {
    pub vendor_id: u16,
    pub product_id: u16,
    pub manufacturer_name: String,
    pub product_name: String,
    pub serial_number: String,
    pub configuration: USBConfiguration,
    pub configurations: Vec<USBConfiguration>,
    pub opened: bool,
}

#[derive(Debug, Clone, Default)]
pub struct USBEndpoint {
    pub direction: USBDirection,
    pub type: USBEndpointType,
    pub packet_size: u32,
}

#[derive(Debug, Clone, Default)]
pub struct USBInTransferResult {
    pub status: USBTransferStatus,
}

#[derive(Debug, Clone, Default)]
pub struct USBInterface {
    pub alternate: USBAlternateInterface,
    pub alternates: Vec<USBAlternateInterface>,
    pub claimed: bool,
}

#[derive(Debug, Clone, Default)]
pub struct USBIsochronousInTransferPacket {
    pub status: USBTransferStatus,
}

#[derive(Debug, Clone, Default)]
pub struct USBIsochronousInTransferResult {
    pub packets: Vec<USBIsochronousInTransferPacket>,
}

#[derive(Debug, Clone, Default)]
pub struct USBIsochronousOutTransferPacket {
    pub bytes_written: u32,
    pub status: USBTransferStatus,
}

#[derive(Debug, Clone, Default)]
pub struct USBIsochronousOutTransferResult {
    pub packets: Vec<USBIsochronousOutTransferPacket>,
}

#[derive(Debug, Clone, Default)]
pub struct USBOutTransferResult {
    pub bytes_written: u32,
    pub status: USBTransferStatus,
}

#[derive(Debug, Clone, Default)]
pub struct UnionTypesTest {
}

#[derive(Debug, Clone, Default)]
pub struct UserActivation {
    pub has_been_active: bool,
    pub is_active: bool,
}

#[derive(Debug, Clone, Default)]
pub struct VTTCue {
    pub region: VTTRegion,
    pub vertical: DirectionSetting,
    pub snap_to_lines: bool,
    pub size: f64,
    pub align: AlignSetting,
    pub text: String,
}

#[derive(Debug, Clone, Default)]
pub struct VTTRegion {
    pub id: String,
    pub width: f64,
    pub lines: u32,
    pub region_anchor_x: f64,
    pub region_anchor_y: f64,
    pub viewport_anchor_x: f64,
    pub viewport_anchor_y: f64,
    pub scroll: ScrollSetting,
}

#[derive(Debug, Clone, Default)]
pub struct ValidityState {
    pub value_missing: bool,
    pub type_mismatch: bool,
    pub pattern_mismatch: bool,
    pub too_long: bool,
    pub too_short: bool,
    pub range_underflow: bool,
    pub range_overflow: bool,
    pub step_mismatch: bool,
    pub bad_input: bool,
    pub custom_error: bool,
    pub valid: bool,
}

#[derive(Debug, Clone, Default)]
pub struct VideoColorSpace {
    pub primaries: VideoColorPrimaries,
    pub transfer: VideoTransferCharacteristics,
    pub matrix: VideoMatrixCoefficients,
    pub full_range: bool,
}

#[derive(Debug, Clone, Default)]
pub struct VideoDecoder {
    pub decode_queue_size: u32,
    pub ondequeue: EventHandler,
    pub state: CodecState,
}

#[derive(Debug, Clone, Default)]
pub struct VideoEncoder {
    pub encode_queue_size: u32,
    pub ondequeue: EventHandler,
    pub state: CodecState,
}

#[derive(Debug, Clone, Default)]
pub struct VideoEncoderBuffer {
    pub id: String,
}

#[derive(Debug, Clone, Default)]
pub struct VideoFrame {
    pub format: VideoPixelFormat,
    pub timestamp: i64,
    pub duration: u64,
    pub coded_width: u32,
    pub coded_height: u32,
    pub coded_rect: DOMRectReadOnly,
    pub visible_rect: DOMRectReadOnly,
    pub rotation: u32,
    pub flip: bool,
    pub display_width: u32,
    pub display_height: u32,
    pub color_space: VideoColorSpace,
}

#[derive(Debug, Clone, Default)]
pub struct VideoPlaybackQuality {
    pub creation_time: DOMHighResTimeStamp,
    pub total_video_frames: u32,
    pub dropped_video_frames: u32,
    pub corrupted_video_frames: u32,
}

#[derive(Debug, Clone, Default)]
pub struct VideoTrack {
    pub id: String,
    pub kind: String,
    pub label: String,
    pub language: String,
    pub selected: bool,
    pub source_buffer: SourceBuffer,
}

#[derive(Debug, Clone, Default)]
pub struct VideoTrackGenerator {
    pub writable: WritableStream,
    pub muted: bool,
    pub track: MediaStreamTrack,
}

#[derive(Debug, Clone, Default)]
pub struct VideoTrackList {
    pub length: u32,
    pub selected_index: i32,
    pub onchange: EventHandler,
    pub onaddtrack: EventHandler,
    pub onremovetrack: EventHandler,
}

#[derive(Debug, Clone, Default)]
pub struct ViewTimeline {
    pub subject: Element,
    pub start_offset: CSSNumericValue,
    pub end_offset: CSSNumericValue,
}

#[derive(Debug, Clone, Default)]
pub struct ViewTransition {
    pub types: ViewTransitionTypeSet,
    pub transition_root: Element,
}

#[derive(Debug, Clone, Default)]
pub struct ViewTransitionTypeSet {
}

#[derive(Debug, Clone, Default)]
pub struct Viewport {
    pub segments: Vec<DOMRect>,
}

#[derive(Debug, Clone, Default)]
pub struct VirtualKeyboard {
    pub bounding_rect: DOMRect,
    pub overlays_content: bool,
    pub ongeometrychange: EventHandler,
}

#[derive(Debug, Clone, Default)]
pub struct VirtualKeyboardGeometryChangeEvent {
}

#[derive(Debug, Clone, Default)]
pub struct VisibilityStateEntry {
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
    pub onresize: EventHandler,
    pub onscroll: EventHandler,
    pub onscrollend: EventHandler,
}

#[derive(Debug, Clone, Default)]
pub struct WGSLLanguageFeatures {
}

#[derive(Debug, Clone, Default)]
pub struct WakeLock {
}

#[derive(Debug, Clone, Default)]
pub struct WakeLockSentinel {
    pub onrelease: EventHandler,
    pub released: bool,
    pub type: WakeLockType,
}

#[derive(Debug, Clone, Default)]
pub struct WaveShaperNode {
    pub oversample: OverSampleType,
}

#[derive(Debug, Clone, Default)]
pub struct WebGL2RenderingContext {
    pub drawing_buffer_width: GLsizei,
    pub drawing_buffer_height: GLsizei,
    pub drawing_buffer_format: GLenum,
    pub drawing_buffer_color_space: PredefinedColorSpace,
    pub unpack_color_space: PredefinedColorSpace,
}

#[derive(Debug, Clone, Default)]
pub struct WebGL2RenderingContextWebGPU {
    pub drawing_buffer_width: GLsizei,
    pub drawing_buffer_height: GLsizei,
    pub drawing_buffer_format: GLenum,
    pub drawing_buffer_color_space: PredefinedColorSpace,
    pub unpack_color_space: PredefinedColorSpace,
}

#[derive(Debug, Clone, Default)]
pub struct WebGLActiveInfo {
    pub size: i32,
    pub type: u32,
    pub name: String,
}

#[derive(Debug, Clone, Default)]
pub struct WebGLBlendFuncExtended {
}

#[derive(Debug, Clone, Default)]
pub struct WebGLBuffer {
}

#[derive(Debug, Clone, Default)]
pub struct WebGLClipCullDistance {
}

#[derive(Debug, Clone, Default)]
pub struct WebGLColorBufferFloat {
}

#[derive(Debug, Clone, Default)]
pub struct WebGLCompressedTextureASTC {
}

#[derive(Debug, Clone, Default)]
pub struct WebGLCompressedTextureETC {
}

#[derive(Debug, Clone, Default)]
pub struct WebGLCompressedTextureETC1 {
}

#[derive(Debug, Clone, Default)]
pub struct WebGLCompressedTexturePVRTC {
}

#[derive(Debug, Clone, Default)]
pub struct WebGLCompressedTextureS3TC {
}

#[derive(Debug, Clone, Default)]
pub struct WebGLCompressedTextureS3TCsRGB {
}

#[derive(Debug, Clone, Default)]
pub struct WebGLContextEvent {
    pub status_message: String,
}

#[derive(Debug, Clone, Default)]
pub struct WebGLDebugRendererInfo {
}

#[derive(Debug, Clone, Default)]
pub struct WebGLDebugShaders {
}

#[derive(Debug, Clone, Default)]
pub struct WebGLDepthTexture {
}

#[derive(Debug, Clone, Default)]
pub struct WebGLDrawBuffers {
}

#[derive(Debug, Clone, Default)]
pub struct WebGLDrawInstancedBaseVertexBaseInstance {
}

#[derive(Debug, Clone, Default)]
pub struct WebGLFramebuffer {
}

#[derive(Debug, Clone, Default)]
pub struct WebGLLoseContext {
}

#[derive(Debug, Clone, Default)]
pub struct WebGLMultiDraw {
}

#[derive(Debug, Clone, Default)]
pub struct WebGLMultiDrawInstancedBaseVertexBaseInstance {
}

#[derive(Debug, Clone, Default)]
pub struct WebGLObject {
}

#[derive(Debug, Clone, Default)]
pub struct WebGLPolygonMode {
}

#[derive(Debug, Clone, Default)]
pub struct WebGLProgram {
}

#[derive(Debug, Clone, Default)]
pub struct WebGLProvokingVertex {
}

#[derive(Debug, Clone, Default)]
pub struct WebGLQuery {
}

#[derive(Debug, Clone, Default)]
pub struct WebGLRenderSharedExponent {
}

#[derive(Debug, Clone, Default)]
pub struct WebGLRenderbuffer {
}

#[derive(Debug, Clone, Default)]
pub struct WebGLRenderingContext {
    pub drawing_buffer_width: GLsizei,
    pub drawing_buffer_height: GLsizei,
    pub drawing_buffer_format: GLenum,
    pub drawing_buffer_color_space: PredefinedColorSpace,
    pub unpack_color_space: PredefinedColorSpace,
}

#[derive(Debug, Clone, Default)]
pub struct WebGLRenderingContextWebGPU {
    pub drawing_buffer_width: GLsizei,
    pub drawing_buffer_height: GLsizei,
    pub drawing_buffer_format: GLenum,
    pub drawing_buffer_color_space: PredefinedColorSpace,
    pub unpack_color_space: PredefinedColorSpace,
}

#[derive(Debug, Clone, Default)]
pub struct WebGLSampler {
}

#[derive(Debug, Clone, Default)]
pub struct WebGLShader {
}

#[derive(Debug, Clone, Default)]
pub struct WebGLShaderPixelLocalStorage {
}

#[derive(Debug, Clone, Default)]
pub struct WebGLShaderPrecisionFormat {
    pub range_min: i32,
    pub range_max: i32,
    pub precision: i32,
}

#[derive(Debug, Clone, Default)]
pub struct WebGLStencilTexturing {
}

#[derive(Debug, Clone, Default)]
pub struct WebGLSync {
}

#[derive(Debug, Clone, Default)]
pub struct WebGLTexture {
}

#[derive(Debug, Clone, Default)]
pub struct WebGLTimerQueryEXT {
}

#[derive(Debug, Clone, Default)]
pub struct WebGLTransformFeedback {
}

#[derive(Debug, Clone, Default)]
pub struct WebGLUniformLocation {
}

#[derive(Debug, Clone, Default)]
pub struct WebGLVertexArrayObject {
}

#[derive(Debug, Clone, Default)]
pub struct WebGLVertexArrayObjectOES {
}

#[derive(Debug, Clone, Default)]
pub struct WebMCPEvent {
    pub tool_name: String,
}

#[derive(Debug, Clone, Default)]
pub struct WebPrintJob {
    pub onjobstatechange: EventHandler,
}

#[derive(Debug, Clone, Default)]
pub struct WebPrinter {
}

#[derive(Debug, Clone, Default)]
pub struct WebPrintingManager {
}

#[derive(Debug, Clone, Default)]
pub struct WebSocket {
    pub url: String,
    pub ready_state: u16,
    pub buffered_amount: u64,
    pub onopen: EventHandler,
    pub onerror: EventHandler,
    pub onclose: EventHandler,
    pub extensions: String,
    pub protocol: String,
    pub onmessage: EventHandler,
    pub binary_type: BinaryType,
}

#[derive(Debug, Clone, Default)]
pub struct WebSocketError {
    pub close_code: u16,
    pub reason: String,
}

#[derive(Debug, Clone, Default)]
pub struct WebSocketStream {
    pub url: String,
}

#[derive(Debug, Clone, Default)]
pub struct WebTransport {
    pub incoming_unidirectional_streams: ReadableStream,
    pub incoming_bidirectional_streams: ReadableStream,
    pub datagrams: WebTransportDatagramDuplexStream,
    pub protocol: String,
    pub congestion_control: WebTransportCongestionControl,
}

#[derive(Debug, Clone, Default)]
pub struct WebTransportBidirectionalStream {
    pub readable: ReadableStream,
    pub writable: WritableStream,
}

#[derive(Debug, Clone, Default)]
pub struct WebTransportDatagramDuplexStream {
    pub readable: ReadableStream,
    pub writable: WritableStream,
    pub max_datagram_size: u32,
    pub incoming_max_age: f64,
    pub outgoing_max_age: f64,
    pub incoming_high_water_mark: i32,
    pub outgoing_high_water_mark: i32,
}

#[derive(Debug, Clone, Default)]
pub struct WebTransportError {
    pub stream_error_code: u32,
    pub source: WebTransportErrorSource,
}

#[derive(Debug, Clone, Default)]
pub struct WebTransportSendGroup {
}

#[derive(Debug, Clone, Default)]
pub struct WebTransportSendStream {
    pub send_group: WebTransportSendGroup,
    pub send_order: i64,
}

#[derive(Debug, Clone, Default)]
pub struct WebView {
}

#[derive(Debug, Clone, Default)]
pub struct WheelEvent {
    pub delta_x: f64,
    pub delta_y: f64,
    pub delta_z: f64,
    pub delta_mode: u32,
    pub wheel_delta_x: i32,
    pub wheel_delta_y: i32,
    pub wheel_delta: i32,
}

#[derive(Debug, Clone, Default)]
pub struct Window {
    pub window: Window,
    pub self: Window,
    pub document: Document,
    pub name: String,
    pub location: Location,
    pub custom_elements: CustomElementRegistry,
    pub history: History,
    pub navigation: Navigation,
    pub locationbar: BarProp,
    pub menubar: BarProp,
    pub personalbar: BarProp,
    pub scrollbars: BarProp,
    pub statusbar: BarProp,
    pub toolbar: BarProp,
    pub status: String,
    pub closed: bool,
    pub frames: Window,
    pub length: u32,
    pub top: Window,
    pub parent: Window,
    pub frame_element: Element,
    pub navigator: Navigator,
    pub origin_agent_cluster: bool,
    pub origin: String,
    pub external: External,
    pub screen: Screen,
    pub inner_width: i32,
    pub inner_height: i32,
    pub scroll_x: f64,
    pub page_x_offset: f64,
    pub scroll_y: f64,
    pub page_y_offset: f64,
    pub visual_viewport: VisualViewport,
    pub viewport: Viewport,
    pub screen_x: i32,
    pub screen_y: i32,
    pub outer_width: i32,
    pub outer_height: i32,
    pub device_pixel_ratio: f64,
    pub onorientationchange: EventHandler,
    pub orientation: i32,
    pub onpageswap: EventHandler,
    pub onpagereveal: EventHandler,
    pub client_information: Navigator,
    pub offscreen_buffering: bool,
    pub screen_left: i32,
    pub screen_top: i32,
    pub default_status: String,
    pub defaultstatus: String,
    pub style_media: StyleMedia,
    pub onsearch: EventHandler,
    pub credentialless: bool,
    pub fence: Fence,
    pub crash_report: CrashReportContext,
    pub test_origin_trial_global_attribute: bool,
    pub onappinstalled: EventHandler,
    pub onbeforeinstallprompt: EventHandler,
    pub cookie_store: CookieStore,
    pub ondevicemotion: EventHandler,
    pub ondeviceorientation: EventHandler,
    pub ondeviceorientationabsolute: EventHandler,
    pub document_picture_in_picture: DocumentPictureInPicture,
    pub launch_queue: LaunchQueue,
    pub shared_storage: SharedStorage,
    pub speech_synthesis: SpeechSynthesis,
    pub spell_check_custom_dictionary: SpellCheckCustomDictionary,
    pub onabort: EventHandler,
    pub onbeforefilter: EventHandler,
    pub onbeforeinput: EventHandler,
    pub onbeforematch: EventHandler,
    pub onbeforetoggle: EventHandler,
    pub onblur: EventHandler,
    pub oncancel: EventHandler,
    pub oncanplay: EventHandler,
    pub oncanplaythrough: EventHandler,
    pub onchange: EventHandler,
    pub onclick: EventHandler,
    pub onclose: EventHandler,
    pub oncommand: EventHandler,
    pub oncomplete: EventHandler,
    pub oncontentvisibilityautostatechange: EventHandler,
    pub oncontextlost: EventHandler,
    pub oncontextmenu: EventHandler,
    pub oncontextrestored: EventHandler,
    pub oncuechange: EventHandler,
    pub ondblclick: EventHandler,
    pub ondrag: EventHandler,
    pub ondragend: EventHandler,
    pub ondragenter: EventHandler,
    pub ondragleave: EventHandler,
    pub ondragover: EventHandler,
    pub ondragstart: EventHandler,
    pub ondrop: EventHandler,
    pub ondurationchange: EventHandler,
    pub onemptied: EventHandler,
    pub onended: EventHandler,
    pub onerror: OnErrorEventHandler,
    pub onfocus: EventHandler,
    pub onformdata: EventHandler,
    pub oninput: EventHandler,
    pub oninvalid: EventHandler,
    pub onkeydown: EventHandler,
    pub onkeypress: EventHandler,
    pub onkeyup: EventHandler,
    pub onload: EventHandler,
    pub onloadeddata: EventHandler,
    pub onloadedmetadata: EventHandler,
    pub onloadstart: EventHandler,
    pub onmousedown: EventHandler,
    pub onmouseenter: EventHandler,
    pub onmouseleave: EventHandler,
    pub onmousemove: EventHandler,
    pub onmouseout: EventHandler,
    pub onmouseover: EventHandler,
    pub onmouseup: EventHandler,
    pub onmousewheel: EventHandler,
    pub onoverscrollcancel: EventHandler,
    pub onoverscrollchanging: EventHandler,
    pub onoverscrollend: EventHandler,
    pub onoverscrollstart: EventHandler,
    pub onpause: EventHandler,
    pub onplay: EventHandler,
    pub onplaying: EventHandler,
    pub onprogress: EventHandler,
    pub onratechange: EventHandler,
    pub onreset: EventHandler,
    pub onresize: EventHandler,
    pub onscroll: EventHandler,
    pub onscrollend: EventHandler,
    pub onsecuritypolicyviolation: EventHandler,
    pub onseeked: EventHandler,
    pub onseeking: EventHandler,
    pub onselect: EventHandler,
    pub onslotchange: EventHandler,
    pub onscrollsnapchange: EventHandler,
    pub onscrollsnapchanging: EventHandler,
    pub onstalled: EventHandler,
    pub onsubmit: EventHandler,
    pub onsuspend: EventHandler,
    pub ontimeupdate: EventHandler,
    pub ontoggle: EventHandler,
    pub onvolumechange: EventHandler,
    pub onwaiting: EventHandler,
    pub onwebkitanimationend: EventHandler,
    pub onwebkitanimationiteration: EventHandler,
    pub onwebkitanimationstart: EventHandler,
    pub onwebkittransitionend: EventHandler,
    pub onwheel: EventHandler,
    pub onauxclick: EventHandler,
    pub ongotpointercapture: EventHandler,
    pub onlostpointercapture: EventHandler,
    pub onpointerdown: EventHandler,
    pub onpointermove: EventHandler,
    pub onpointerrawupdate: EventHandler,
    pub onpointerup: EventHandler,
    pub onpointercancel: EventHandler,
    pub onpointerover: EventHandler,
    pub onpointerout: EventHandler,
    pub onpointerenter: EventHandler,
    pub onpointerleave: EventHandler,
    pub ontouchcancel: EventHandler,
    pub ontouchend: EventHandler,
    pub ontouchmove: EventHandler,
    pub ontouchstart: EventHandler,
    pub onselectstart: EventHandler,
    pub onselectionchange: EventHandler,
    pub onanimationcancel: EventHandler,
    pub onanimationend: EventHandler,
    pub onanimationiteration: EventHandler,
    pub onanimationstart: EventHandler,
    pub ontransitionrun: EventHandler,
    pub ontransitionstart: EventHandler,
    pub ontransitionend: EventHandler,
    pub ontransitioncancel: EventHandler,
    pub onbeforexrselect: EventHandler,
    pub onafterprint: EventHandler,
    pub onbeforeprint: EventHandler,
    pub onbeforeunload: OnBeforeUnloadEventHandler,
    pub onhashchange: EventHandler,
    pub onlanguagechange: EventHandler,
    pub onmessage: EventHandler,
    pub onmessageerror: EventHandler,
    pub onmove: EventHandler,
    pub onoffline: EventHandler,
    pub ononline: EventHandler,
    pub onpagehide: EventHandler,
    pub onpageshow: EventHandler,
    pub onpopstate: EventHandler,
    pub onrejectionhandled: EventHandler,
    pub onstorage: EventHandler,
    pub ontimezonechange: EventHandler,
    pub onunhandledrejection: EventHandler,
    pub onunload: EventHandler,
    pub ongamepadconnected: EventHandler,
    pub ongamepaddisconnected: EventHandler,
    pub ongamepadrawinputchanged: EventHandler,
    pub is_secure_context: bool,
    pub cross_origin_isolated: bool,
    pub cross_origin_embedder_policy: String,
    pub scheduler: Scheduler,
    pub performance: Performance,
    pub trusted_types: TrustedTypePolicyFactory,
    pub caches: CacheStorage,
    pub crypto: Crypto,
    pub indexed_d_b: IDBFactory,
    pub printing: WebPrintingManager,
    pub local_storage: Storage,
    pub session_storage: Storage,
}

#[derive(Debug, Clone, Default)]
pub struct WindowClient {
    pub visibility_state: VisibilityState,
    pub focused: bool,
}

#[derive(Debug, Clone, Default)]
pub struct WindowControlsOverlay {
    pub visible: bool,
    pub ongeometrychange: EventHandler,
}

#[derive(Debug, Clone, Default)]
pub struct WindowControlsOverlayGeometryChangeEvent {
    pub titlebar_area_rect: DOMRect,
    pub visible: bool,
}

#[derive(Debug, Clone, Default)]
pub struct WindowProperties {
}

#[derive(Debug, Clone, Default)]
pub struct Worker {
    pub onmessage: EventHandler,
    pub onerror: EventHandler,
}

#[derive(Debug, Clone, Default)]
pub struct WorkerGlobalScope {
    pub self: WorkerGlobalScope,
    pub location: WorkerLocation,
    pub onerror: OnErrorEventHandler,
    pub onlanguagechange: EventHandler,
    pub ontimezonechange: EventHandler,
    pub navigator: WorkerNavigator,
    pub onrejectionhandled: EventHandler,
    pub onunhandledrejection: EventHandler,
    pub origin: String,
    pub is_secure_context: bool,
    pub cross_origin_isolated: bool,
    pub cross_origin_embedder_policy: String,
    pub scheduler: Scheduler,
    pub performance: Performance,
    pub trusted_types: TrustedTypePolicyFactory,
    pub caches: CacheStorage,
    pub crypto: Crypto,
    pub indexed_d_b: IDBFactory,
    pub printing: WebPrintingManager,
    pub fonts: FontFaceSet,
}

#[derive(Debug, Clone, Default)]
pub struct WorkerInternals {
}

#[derive(Debug, Clone, Default)]
pub struct WorkerLocation {
    pub href: String,
    pub origin: String,
    pub protocol: String,
    pub host: String,
    pub hostname: String,
    pub port: String,
    pub pathname: String,
    pub search: String,
    pub hash: String,
}

#[derive(Debug, Clone, Default)]
pub struct WorkerNavigator {
    pub hid: HID,
    pub media_capabilities: MediaCapabilities,
    pub permissions: Permissions,
    pub serial: Serial,
    pub service_worker: ServiceWorkerContainer,
    pub wake_lock: WakeLock,
    pub usb: USB,
    pub hardware_concurrency: u64,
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
    pub user_agent_data: NavigatorUAData,
    pub storage_buckets: StorageBucketManager,
    pub locks: LockManager,
    pub ml: ML,
    pub connection: NetworkInformation,
    pub storage: StorageManager,
    pub gpu: GPU,
}

#[derive(Debug, Clone, Default)]
pub struct Worklet {
}

#[derive(Debug, Clone, Default)]
pub struct WorkletAnimation {
    pub animator_name: String,
    pub effect: AnimationEffect,
    pub timeline: AnimationTimeline,
    pub play_state: AnimationPlayState,
    pub current_time: f64,
    pub start_time: f64,
    pub playback_rate: f64,
}

#[derive(Debug, Clone, Default)]
pub struct WorkletAnimationEffect {
    pub local_time: f64,
}

#[derive(Debug, Clone, Default)]
pub struct WorkletGlobalScope {
}

#[derive(Debug, Clone, Default)]
pub struct WorkletGroupEffect {
}

#[derive(Debug, Clone, Default)]
pub struct WritableStream {
    pub locked: bool,
}

#[derive(Debug, Clone, Default)]
pub struct WritableStreamDefaultController {
    pub signal: AbortSignal,
}

#[derive(Debug, Clone, Default)]
pub struct WritableStreamDefaultWriter {
}

#[derive(Debug, Clone, Default)]
pub struct Writer {
    pub shared_context: String,
    pub tone: WriterTone,
    pub format: WriterFormat,
    pub length: WriterLength,
    pub expected_input_languages: Vec<String>,
    pub expected_context_languages: Vec<String>,
    pub output_language: String,
    pub input_quota: f64,
}

#[derive(Debug, Clone, Default)]
pub struct XMLDocument {
}

#[derive(Debug, Clone, Default)]
pub struct XMLHttpRequest {
    pub onreadystatechange: EventHandler,
    pub ready_state: u16,
    pub timeout: u32,
    pub with_credentials: bool,
    pub upload: XMLHttpRequestUpload,
    pub response_u_r_l: String,
    pub status: u16,
    pub status_text: String,
    pub response_type: XMLHttpRequestResponseType,
    pub response_text: String,
    pub response_x_m_l: Document,
}

#[derive(Debug, Clone, Default)]
pub struct XMLHttpRequestEventTarget {
    pub onloadstart: EventHandler,
    pub onprogress: EventHandler,
    pub onabort: EventHandler,
    pub onerror: EventHandler,
    pub onload: EventHandler,
    pub ontimeout: EventHandler,
    pub onloadend: EventHandler,
}

#[derive(Debug, Clone, Default)]
pub struct XMLHttpRequestUpload {
}

#[derive(Debug, Clone, Default)]
pub struct XMLSerializer {
}

#[derive(Debug, Clone, Default)]
pub struct XPathEvaluator {
}

#[derive(Debug, Clone, Default)]
pub struct XPathExpression {
}

#[derive(Debug, Clone, Default)]
pub struct XPathResult {
    pub result_type: u16,
    pub number_value: f64,
    pub string_value: String,
    pub boolean_value: bool,
    pub single_node_value: Node,
    pub invalid_iterator_state: bool,
    pub snapshot_length: u32,
}

#[derive(Debug, Clone, Default)]
pub struct XRAnchor {
    pub anchor_space: XRSpace,
}

#[derive(Debug, Clone, Default)]
pub struct XRAnchorSet {
}

#[derive(Debug, Clone, Default)]
pub struct XRBoundedReferenceSpace {
    pub bounds_geometry: Vec<DOMPointReadOnly>,
}

#[derive(Debug, Clone, Default)]
pub struct XRCPUDepthInformation {
}

#[derive(Debug, Clone, Default)]
pub struct XRCamera {
    pub width: i32,
    pub height: i32,
}

#[derive(Debug, Clone, Default)]
pub struct XRCompositionLayer {
    pub layout: XRLayerLayout,
    pub blend_texture_source_alpha: bool,
    pub force_mono_presentation: bool,
    pub opacity: f64,
    pub mip_levels: u32,
    pub needs_redraw: bool,
}

#[derive(Debug, Clone, Default)]
pub struct XRCubeLayer {
    pub space: XRSpace,
    pub orientation: DOMPointReadOnly,
    pub onredraw: EventHandler,
}

#[derive(Debug, Clone, Default)]
pub struct XRCylinderLayer {
    pub space: XRSpace,
    pub transform: XRRigidTransform,
    pub radius: f64,
    pub central_angle: f64,
    pub aspect_ratio: f64,
    pub onredraw: EventHandler,
}

#[derive(Debug, Clone, Default)]
pub struct XRDOMOverlayState {
    pub type: XRDOMOverlayType,
}

#[derive(Debug, Clone, Default)]
pub struct XRDepthInformation {
    pub width: u32,
    pub height: u32,
    pub norm_depth_buffer_from_norm_view: XRRigidTransform,
    pub raw_value_to_meters: f64,
    pub transform: XRRigidTransform,
}

#[derive(Debug, Clone, Default)]
pub struct XREquirectLayer {
    pub space: XRSpace,
    pub transform: XRRigidTransform,
    pub radius: f64,
    pub central_horizontal_angle: f64,
    pub upper_vertical_angle: f64,
    pub lower_vertical_angle: f64,
    pub onredraw: EventHandler,
}

#[derive(Debug, Clone, Default)]
pub struct XRFrame {
    pub session: XRSession,
    pub tracked_anchors: XRAnchorSet,
    pub detected_planes: XRPlaneSet,
    pub detected_meshes: XRMeshSet,
}

#[derive(Debug, Clone, Default)]
pub struct XRGPUBinding {
    pub native_projection_scale_factor: f64,
}

#[derive(Debug, Clone, Default)]
pub struct XRGPUSubImage {
    pub color_texture: GPUTexture,
    pub depth_stencil_texture: GPUTexture,
    pub motion_vector_texture: GPUTexture,
}

#[derive(Debug, Clone, Default)]
pub struct XRHand {
    pub size: u32,
}

#[derive(Debug, Clone, Default)]
pub struct XRHitTestResult {
}

#[derive(Debug, Clone, Default)]
pub struct XRHitTestSource {
}

#[derive(Debug, Clone, Default)]
pub struct XRImageTrackingResult {
    pub image_space: XRSpace,
    pub index: u32,
    pub tracking_state: XRImageTrackingState,
    pub measured_width_in_meters: f64,
}

#[derive(Debug, Clone, Default)]
pub struct XRInputSource {
    pub handedness: XRHandedness,
    pub target_ray_mode: XRTargetRayMode,
    pub target_ray_space: XRSpace,
    pub grip_space: XRSpace,
    pub gamepad: Gamepad,
    pub hand: XRHand,
    pub profiles: Vec<String>,
}

#[derive(Debug, Clone, Default)]
pub struct XRInputSourceArray {
    pub length: u32,
}

#[derive(Debug, Clone, Default)]
pub struct XRInputSourceEvent {
    pub frame: XRFrame,
    pub input_source: XRInputSource,
}

#[derive(Debug, Clone, Default)]
pub struct XRInputSourcesChangeEvent {
    pub session: XRSession,
    pub added: Vec<XRInputSource>,
    pub removed: Vec<XRInputSource>,
}

#[derive(Debug, Clone, Default)]
pub struct XRJointPose {
    pub radius: f64,
}

#[derive(Debug, Clone, Default)]
pub struct XRJointSpace {
    pub joint_name: XRHandJoint,
}

#[derive(Debug, Clone, Default)]
pub struct XRLayer {
}

#[derive(Debug, Clone, Default)]
pub struct XRLayerEvent {
    pub layer: XRLayer,
}

#[derive(Debug, Clone, Default)]
pub struct XRLightEstimate {
    pub primary_light_direction: DOMPointReadOnly,
    pub primary_light_intensity: DOMPointReadOnly,
}

#[derive(Debug, Clone, Default)]
pub struct XRLightProbe {
    pub probe_space: XRSpace,
    pub onreflectionchange: EventHandler,
}

#[derive(Debug, Clone, Default)]
pub struct XRMesh {
    pub mesh_space: XRSpace,
    pub last_changed_time: DOMHighResTimeStamp,
    pub semantic_label: String,
}

#[derive(Debug, Clone, Default)]
pub struct XRMeshSet {
}

#[derive(Debug, Clone, Default)]
pub struct XRPlane {
    pub plane_space: XRSpace,
    pub polygon: Vec<DOMPointReadOnly>,
    pub orientation: XRPlaneOrientation,
    pub last_changed_time: DOMHighResTimeStamp,
    pub semantic_label: String,
}

#[derive(Debug, Clone, Default)]
pub struct XRPlaneSet {
}

#[derive(Debug, Clone, Default)]
pub struct XRPose {
    pub transform: XRRigidTransform,
    pub linear_velocity: DOMPointReadOnly,
    pub angular_velocity: DOMPointReadOnly,
    pub emulated_position: bool,
}

#[derive(Debug, Clone, Default)]
pub struct XRProjectionLayer {
    pub texture_width: u32,
    pub texture_height: u32,
    pub texture_array_length: u32,
    pub ignore_depth_values: bool,
    pub fixed_foveation: f64,
    pub delta_pose: XRRigidTransform,
}

#[derive(Debug, Clone, Default)]
pub struct XRQuadLayer {
    pub space: XRSpace,
    pub transform: XRRigidTransform,
    pub width: f64,
    pub height: f64,
    pub onredraw: EventHandler,
}

#[derive(Debug, Clone, Default)]
pub struct XRRay {
    pub origin: DOMPointReadOnly,
    pub direction: DOMPointReadOnly,
}

#[derive(Debug, Clone, Default)]
pub struct XRReferenceSpace {
    pub onreset: EventHandler,
}

#[derive(Debug, Clone, Default)]
pub struct XRReferenceSpaceEvent {
    pub reference_space: XRReferenceSpace,
    pub transform: XRRigidTransform,
}

#[derive(Debug, Clone, Default)]
pub struct XRRenderState {
    pub depth_near: f64,
    pub depth_far: f64,
    pub inline_vertical_field_of_view: f64,
    pub base_layer: XRWebGLLayer,
    pub layers: Vec<XRLayer>,
}

#[derive(Debug, Clone, Default)]
pub struct XRRigidTransform {
    pub position: DOMPointReadOnly,
    pub orientation: DOMPointReadOnly,
    pub inverse: XRRigidTransform,
}

#[derive(Debug, Clone, Default)]
pub struct XRSession {
    pub environment_blend_mode: XREnvironmentBlendMode,
    pub interaction_mode: XRInteractionMode,
    pub visibility_state: XRVisibilityState,
    pub frame_rate: f64,
    pub render_state: XRRenderState,
    pub input_sources: XRInputSourceArray,
    pub dom_overlay_state: XRDOMOverlayState,
    pub preferred_reflection_format: XRReflectionFormat,
    pub enabled_features: Vec<String>,
    pub is_system_keyboard_supported: bool,
    pub max_render_layers: u16,
    pub onend: EventHandler,
    pub onselect: EventHandler,
    pub oninputsourceschange: EventHandler,
    pub onselectstart: EventHandler,
    pub onselectend: EventHandler,
    pub onvisibilitychange: EventHandler,
    pub onsqueeze: EventHandler,
    pub onsqueezestart: EventHandler,
    pub onsqueezeend: EventHandler,
    pub onvisibilitymaskchange: EventHandler,
    pub onframeratechange: EventHandler,
    pub depth_usage: XRDepthUsage,
    pub depth_data_format: XRDepthDataFormat,
    pub depth_type: XRDepthType,
    pub depth_active: bool,
}

#[derive(Debug, Clone, Default)]
pub struct XRSessionEvent {
    pub session: XRSession,
}

#[derive(Debug, Clone, Default)]
pub struct XRSpace {
}

#[derive(Debug, Clone, Default)]
pub struct XRSubImage {
    pub viewport: XRViewport,
}

#[derive(Debug, Clone, Default)]
pub struct XRSystem {
    pub ondevicechange: EventHandler,
}

#[derive(Debug, Clone, Default)]
pub struct XRTransientInputHitTestResult {
    pub input_source: XRInputSource,
    pub results: Vec<XRHitTestResult>,
}

#[derive(Debug, Clone, Default)]
pub struct XRTransientInputHitTestSource {
}

#[derive(Debug, Clone, Default)]
pub struct XRView {
    pub eye: XREye,
    pub index: u32,
    pub recommended_viewport_scale: f64,
    pub is_first_person_observer: bool,
    pub camera: XRCamera,
    pub transform: XRRigidTransform,
}

#[derive(Debug, Clone, Default)]
pub struct XRViewerPose {
    pub views: Vec<XRView>,
}

#[derive(Debug, Clone, Default)]
pub struct XRViewport {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

#[derive(Debug, Clone, Default)]
pub struct XRVisibilityMaskChangeEvent {
    pub session: XRSession,
    pub eye: XREye,
    pub index: u32,
}

#[derive(Debug, Clone, Default)]
pub struct XRWebGLBinding {
    pub native_projection_scale_factor: f64,
    pub uses_depth_values: bool,
}

#[derive(Debug, Clone, Default)]
pub struct XRWebGLDepthInformation {
    pub texture: WebGLTexture,
}

#[derive(Debug, Clone, Default)]
pub struct XRWebGLLayer {
    pub antialias: bool,
    pub ignore_depth_values: bool,
    pub framebuffer_width: u32,
    pub framebuffer_height: u32,
    pub framebuffer: WebGLFramebuffer,
}

#[derive(Debug, Clone, Default)]
pub struct XRWebGLSubImage {
    pub color_texture: WebGLTexture,
    pub depth_stencil_texture: WebGLTexture,
    pub motion_vector_texture: WebGLTexture,
    pub image_index: u32,
    pub color_texture_width: u32,
    pub color_texture_height: u32,
    pub depth_stencil_texture_width: u32,
    pub depth_stencil_texture_height: u32,
    pub motion_vector_texture_width: u32,
    pub motion_vector_texture_height: u32,
}

#[derive(Debug, Clone, Default)]
pub struct XSLTProcessor {
}

