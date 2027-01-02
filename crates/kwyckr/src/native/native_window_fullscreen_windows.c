static LONG_PTR kwyckr_fullscreen_style;
static RECT kwyckr_fullscreen_bounds;
static int kwyckr_fullscreen_active;

static BOOL kwyckr_window_toggle_fullscreen(HWND window) {
  if (!kwyckr_fullscreen_active) {
    MONITORINFO info = {sizeof(MONITORINFO)};
    if (!GetWindowRect(window, &kwyckr_fullscreen_bounds) || !GetMonitorInfoW(MonitorFromWindow(window, MONITOR_DEFAULTTONEAREST), &info)) return FALSE;
    kwyckr_fullscreen_style = GetWindowLongPtrW(window, GWL_STYLE);
    SetWindowLongPtrW(window, GWL_STYLE, kwyckr_fullscreen_style & ~(LONG_PTR)WS_OVERLAPPEDWINDOW);
    SetWindowPos(window, HWND_TOP, info.rcMonitor.left, info.rcMonitor.top, info.rcMonitor.right - info.rcMonitor.left, info.rcMonitor.bottom - info.rcMonitor.top, SWP_NOOWNERZORDER | SWP_FRAMECHANGED);
  } else {
    SetWindowLongPtrW(window, GWL_STYLE, kwyckr_fullscreen_style);
    SetWindowPos(window, NULL, kwyckr_fullscreen_bounds.left, kwyckr_fullscreen_bounds.top, kwyckr_fullscreen_bounds.right - kwyckr_fullscreen_bounds.left, kwyckr_fullscreen_bounds.bottom - kwyckr_fullscreen_bounds.top, SWP_NOOWNERZORDER | SWP_FRAMECHANGED);
  }
  kwyckr_fullscreen_active = !kwyckr_fullscreen_active;
  return TRUE;
}
