# surfacephp/force-update

Minimum Android build check and Play Store handoff. Supply your trusted minimum versionCode. check returns installed, minimum and required; enforce it in your own UI. In Go this checks the preview client.

Android 13+ · MIT. Install from a private Composer repository and rebuild the app.
Each call returns a `Surface\NativeRequest`; handle errors and cancellation.

```php
use Surface\ForceUpdate\ForceUpdate;
```

- `ForceUpdate::check(int $minimum)`
- `ForceUpdate::openStore()`
