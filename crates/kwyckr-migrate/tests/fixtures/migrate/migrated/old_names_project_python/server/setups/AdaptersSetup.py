@setup
@when_profile("test","development")
@when_setting({"name":"catalog.enabled","havingValue":"true","matchIfMissing":false})
class AdaptersSetup:
    @staticmethod
    def configure(execution):
        return {
            'caches': {'catalog': BackendDelegate},
            'http': {'api': BackendDelegate},
            'entities': {'data': BackendDelegate},
            'authorize': BackendDelegate.authorize,
            'authorizeEntity': BackendDelegate.authorize_entity,
        }

