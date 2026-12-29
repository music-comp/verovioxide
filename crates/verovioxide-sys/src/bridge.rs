//! Internal CXX transport. All operations require the caller to serialize
//! native access and enforce the Toolkit method's native preconditions.
#[cxx::bridge(namespace = "verovioxide_bridge")]
pub mod ffi {
    unsafe extern "C++" {
        include!("bridge.h");
        type Native;
        unsafe fn make_native(with_resources: bool, path: &[u8]) -> Result<UniquePtr<Native>>;
        unsafe fn set_log_level(level: i32) -> Result<()>;
        unsafe fn set_log_buffer(enabled: bool) -> Result<()>;
        unsafe fn set_default_resource_path(path: &[u8]) -> Result<()>;
        unsafe fn default_resource_path() -> Result<Vec<u8>>;
        unsafe fn test_exception(kind: i32) -> Result<()>;
        unsafe fn test_host_policy(self: Pin<&mut Native>, data: &[u8]) -> Result<bool>;
        unsafe fn load_file(self: Pin<&mut Native>, a0: &[u8]) -> Result<bool>;
        unsafe fn load_data(self: Pin<&mut Native>, a0: &[u8]) -> Result<bool>;
        unsafe fn load_zip_data_base64(self: Pin<&mut Native>, a0: &[u8]) -> Result<bool>;
        unsafe fn load_zip_data_buffer(self: Pin<&mut Native>, a0: &[u8], a1: i32) -> Result<bool>;
        unsafe fn set_input_from(self: Pin<&mut Native>, a0: &[u8]) -> Result<bool>;
        unsafe fn set_output_to(self: Pin<&mut Native>, a0: &[u8]) -> Result<bool>;
        unsafe fn validate_pae(self: Pin<&mut Native>, a0: &[u8]) -> Result<Vec<u8>>;
        unsafe fn validate_pae_file(self: Pin<&mut Native>, a0: &[u8]) -> Result<Vec<u8>>;
        unsafe fn select(self: Pin<&mut Native>, a0: &[u8]) -> Result<bool>;
        unsafe fn redo_page_pitch_pos_layout(self: Pin<&mut Native>) -> Result<()>;
        unsafe fn reset_xml_id_seed(self: Pin<&mut Native>, a0: i32) -> Result<()>;
        unsafe fn get_option_usage_string(self: Pin<&mut Native>) -> Result<Vec<u8>>;
        unsafe fn print_option_usage(self: Pin<&mut Native>, a0: &[u8]) -> Result<Vec<u8>>;
        unsafe fn render_to_svg(self: Pin<&mut Native>, a0: i32, a1: bool) -> Result<Vec<u8>>;
        unsafe fn get_page_count(self: Pin<&mut Native>) -> Result<i32>;
        unsafe fn set_options(self: Pin<&mut Native>, a0: &[u8]) -> Result<bool>;
        unsafe fn get_options(self: Pin<&mut Native>) -> Result<Vec<u8>>;
        unsafe fn get_default_options(self: Pin<&mut Native>) -> Result<Vec<u8>>;
        unsafe fn get_available_options(self: Pin<&mut Native>) -> Result<Vec<u8>>;
        unsafe fn reset_options(self: Pin<&mut Native>) -> Result<()>;
        unsafe fn get_version(self: Pin<&mut Native>) -> Result<Vec<u8>>;
        unsafe fn get_log(self: Pin<&mut Native>) -> Result<Vec<u8>>;
        unsafe fn get_mei(self: Pin<&mut Native>, a0: &[u8]) -> Result<Vec<u8>>;
        unsafe fn get_humdrum(self: Pin<&mut Native>) -> Result<Vec<u8>>;
        unsafe fn convert_humdrum_to_humdrum(self: Pin<&mut Native>, a0: &[u8]) -> Result<Vec<u8>>;
        unsafe fn convert_humdrum_to_midi(self: Pin<&mut Native>, a0: &[u8]) -> Result<Vec<u8>>;
        unsafe fn convert_mei_to_humdrum(self: Pin<&mut Native>, a0: &[u8]) -> Result<Vec<u8>>;
        unsafe fn render_data(self: Pin<&mut Native>, a0: &[u8], a1: &[u8]) -> Result<Vec<u8>>;
        unsafe fn render_to_midi(self: Pin<&mut Native>) -> Result<Vec<u8>>;
        unsafe fn render_to_pae(self: Pin<&mut Native>) -> Result<Vec<u8>>;
        unsafe fn render_to_timemap(self: Pin<&mut Native>, a0: &[u8]) -> Result<Vec<u8>>;
        unsafe fn render_to_expansion_map(self: Pin<&mut Native>) -> Result<Vec<u8>>;
        unsafe fn get_scale(self: Pin<&mut Native>) -> Result<i32>;
        unsafe fn set_scale(self: Pin<&mut Native>, a0: i32) -> Result<bool>;
        unsafe fn get_id(self: Pin<&mut Native>) -> Result<Vec<u8>>;
        unsafe fn get_resource_path(self: Pin<&mut Native>) -> Result<Vec<u8>>;
        unsafe fn set_resource_path(self: Pin<&mut Native>, a0: &[u8]) -> Result<bool>;
        unsafe fn get_page_with_element(self: Pin<&mut Native>, a0: &[u8]) -> Result<i32>;
        unsafe fn get_element_attr(self: Pin<&mut Native>, a0: &[u8]) -> Result<Vec<u8>>;
        unsafe fn get_elements_at_time(self: Pin<&mut Native>, a0: i32) -> Result<Vec<u8>>;
        unsafe fn get_time_for_element(self: Pin<&mut Native>, a0: &[u8]) -> Result<i32>;
        unsafe fn get_expansion_ids_for_element(
            self: Pin<&mut Native>,
            a0: &[u8],
        ) -> Result<Vec<u8>>;
        unsafe fn get_midi_values_for_element(self: Pin<&mut Native>, a0: &[u8])
        -> Result<Vec<u8>>;
        unsafe fn get_notated_id_for_element(self: Pin<&mut Native>, a0: &[u8]) -> Result<Vec<u8>>;
        unsafe fn get_times_for_element(self: Pin<&mut Native>, a0: &[u8]) -> Result<Vec<u8>>;
        unsafe fn get_descriptive_features(self: Pin<&mut Native>, a0: &[u8]) -> Result<Vec<u8>>;
        unsafe fn redo_layout(self: Pin<&mut Native>, a0: &[u8]) -> Result<()>;
        unsafe fn edit(self: Pin<&mut Native>, a0: &[u8]) -> Result<bool>;
        unsafe fn edit_response(self: Pin<&mut Native>) -> Result<Vec<u8>>;
        unsafe fn edit_status(self: Pin<&mut Native>) -> Result<Vec<u8>>;
        unsafe fn export_to_music_xml(self: Pin<&mut Native>) -> Result<Vec<u8>>;
        unsafe fn render_to_midi_json(self: Pin<&mut Native>) -> Result<Vec<u8>>;
        unsafe fn register_text_font(
            self: Pin<&mut Native>,
            a0: &[u8],
            a1: i32,
            a2: &[u8],
        ) -> Result<Vec<u8>>;
        unsafe fn register_music_font(
            self: Pin<&mut Native>,
            a0: &[u8],
            a1: i32,
            a2: &[u8],
            a3: &[u8],
        ) -> Result<Vec<u8>>;
        unsafe fn register_text_font_base64(
            self: Pin<&mut Native>,
            a0: &[u8],
            a1: &[u8],
        ) -> Result<Vec<u8>>;
        unsafe fn register_music_font_base64(
            self: Pin<&mut Native>,
            a0: &[u8],
            a1: &[u8],
            a2: &[u8],
        ) -> Result<Vec<u8>>;
        unsafe fn register_text_font_file(
            self: Pin<&mut Native>,
            a0: &[u8],
            a1: &[u8],
        ) -> Result<Vec<u8>>;
        unsafe fn register_music_font_file(
            self: Pin<&mut Native>,
            a0: &[u8],
            a1: &[u8],
            a2: &[u8],
        ) -> Result<Vec<u8>>;
    }
}
