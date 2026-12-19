<p align="center">
  <a href="https://github.com/SurfacePHP/surface"><img src="docs/banner.svg" alt="SurfacePHP Force Update" width="100%"></a>
</p>

<p align="center"><strong>Check the installed Android build against your minimum supported version.</strong></p>

<p align="center">
  <a href="https://packagist.org/packages/surfacephp/force-update"><img alt="Packagist downloads" src="https://img.shields.io/packagist/dt/surfacephp/force-update?style=flat-square&amp;logo=packagist"></a>
</p>

<p align="center">
  <a href="#installation">Installation</a> ·
  <a href="#usage">Usage</a> ·
  <a href="src/ForceUpdate.php">PHP API</a> ·
  <a href="https://github.com/SurfacePHP/surface/blob/main/docs/plugins.md">Plugin guide</a> ·
  <a href="LICENSE">MIT</a> ·
  <a href="#sponsors">Sponsors</a>
</p>

## Installation

```sh
composer require surfacephp/force-update
```

Rebuild your Android app (API 33+).

The iOS development backend compares integer `CFBundleVersion` values.
Set `SURFACE_APP_STORE_ID` to your numeric App Store ID to enable `openStore()`.

## Usage

Compare the installed `versionCode` with build 42 before offering a Play Store link:

```php
use Surface\ForceUpdate\ForceUpdate;

ForceUpdate::check(minimum: 42)->then(function (array $build): void {
    echo $build['required'] ? 'Update required' : 'Supported';
});
```

<details>
<summary>API notes and limitations</summary>

Minimum Android build check and Play Store handoff. Supply your trusted minimum versionCode. check returns installed, minimum and required; enforce it in your own UI. In Go this checks the preview client.

- `ForceUpdate::check(int $minimum)`
- `ForceUpdate::openStore()`

</details>

## Sponsors

**Fully funded by [Layeron](https://layeron.dev).** · [Open Collective](https://opencollective.com/surfacephp) · [Become a sponsor](https://github.com/SurfacePHP/surface#sponsors)


## Desktop support

Rebuild the desktop plugin for each release with SURFACE_APP_BUILD (positive integer) and SURFACE_UPDATE_URL (HTTPS download page) set at Cargo build time. Install this app-specific binary in the project plugin cache. check compares integer builds; openStore opens the configured page without installing anything.
