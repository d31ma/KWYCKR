typedef struct { const char *service; int language; } KwyckrServiceCompanion;
static const KwyckrServiceCompanion KWYCKR_SERVICE_COMPANIONS[] = {
__SERVICE_COMPANIONS__
  { NULL, 0 }
};

static int kwyckr_service_companion(const char *payload) {
  for (size_t index = 0; KWYCKR_SERVICE_COMPANIONS[index].service != NULL; index++) {
    const KwyckrServiceCompanion *entry = &KWYCKR_SERVICE_COMPANIONS[index];
    if (kwyckr_payload_string_matches(payload, "service", entry->service)) return entry->language;
  }
  return 0;
}
