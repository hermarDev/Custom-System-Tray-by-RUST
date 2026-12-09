use std::ffi::c_void;

// Layout of Qt 6's QPluginMetaData in QtCore/qplugin.h.
#[repr(C)]
pub struct QPluginMetaData {
    data: *const c_void,
    size: usize,
}

unsafe extern "C" {
    fn customtray_plugin_instance() -> *mut c_void;
    fn customtray_plugin_query_metadata() -> QPluginMetaData;
}

// Export the moc entry points through Rust's cdylib symbol list.
#[unsafe(no_mangle)]
pub extern "C" fn qt_plugin_instance() -> *mut c_void {
    // SAFETY: Qt calls this on the engine thread and owns the returned QObject.
    unsafe { customtray_plugin_instance() }
}

#[unsafe(no_mangle)]
pub extern "C" fn qt_plugin_query_metadata_v2() -> QPluginMetaData {
    // SAFETY: moc returns a pointer to static metadata and its byte length.
    unsafe { customtray_plugin_query_metadata() }
}
