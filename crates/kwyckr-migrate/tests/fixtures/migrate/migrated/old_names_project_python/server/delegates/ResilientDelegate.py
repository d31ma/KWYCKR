from typing import Annotated

@delegate
class ResilientDelegate:
    behaviors: Annotated[object, needs]
    attempts = 0
    @retry({"maxRetries":3,"delayMs":0,"multiplier":1,"maxDelayMs":50,"jitterMs":0})
    async def flaky(self):
        ResilientDelegate.attempts += 1
        if ResilientDelegate.attempts < 3:
            raise RuntimeError('transient')
        return ResilientDelegate.attempts
    @max_at_once({"limit":2,"policy":"block"})
    async def bounded(self, value):
        return value

