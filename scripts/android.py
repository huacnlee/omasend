#!/usr/bin/env python3
"""Build NSH's Android app, include native system services, and sign the APK."""
import argparse
import hashlib
import json
import os
import platform
from pathlib import Path
import shutil
import subprocess
import tomllib
import zipfile

ROOT = Path(__file__).resolve().parents[1]
ANDROID_TARGETS = {'arm64-v8a': 'aarch64-linux-android', 'x86_64': 'x86_64-linux-android'}


def run(*args, **kwargs):
    return subprocess.run([str(arg) for arg in args], cwd=ROOT, check=True, **kwargs)


def supported_abis(runtime):
    available = {name.split('/')[1] for name in runtime.namelist()
                 if name.startswith('lib/') and name.endswith('/libnsh.so')}
    missing = ANDROID_TARGETS.keys() - available
    if missing:
        raise SystemExit(f'Android runtime is missing supported ABIs: {", ".join(sorted(missing))}')
    return ANDROID_TARGETS


def include_runtime_entry(name):
    return name.startswith('assets/') or (name.startswith('lib/') and name.split('/')[1] in ANDROID_TARGETS)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--keystore', required=True, type=Path)
    parser.add_argument('--alias', default='omasend')
    args = parser.parse_args()
    if not os.environ.get('NSH_KEYSTORE_PASSWORD'):
        parser.error('Set NSH_KEYSTORE_PASSWORD for the release keystore')
    version = tomllib.loads((ROOT / 'ext/omasend/Cargo.toml').read_text())['package']['version']
    major, minor, patch = map(int, version.split('.'))
    version_code = str(major * 1_000_000 + minor * 10_000 + patch * 100)
    sdk = Path(os.environ.get('ANDROID_HOME', str(Path.home() / 'Library/Android/sdk')))
    tools = max((sdk / 'build-tools').iterdir(), key=lambda path: tuple(map(int, path.name.split('.'))))
    android_jar = sdk / 'platforms/android-35/android.jar'
    # NSH builds the Rust app and Android runtime.
    # NSH packages only phones' ABIs unless told; keep the emulator's x86_64.
    run('nsh', 'package', '--target', 'android', '--app-version', version,
        '--build', version_code, '--icon', 'assets/omasend.png',
        '--abi', ','.join(ANDROID_TARGETS),
        '--keystore', args.keystore, '--key-alias', args.alias)
    # Relink only the runner with 16 KB ELF segments for newer Android devices.
    ndk = Path(os.environ['ANDROID_NDK_HOME'])
    host = 'darwin-x86_64' if platform.system() == 'Darwin' else 'linux-x86_64'
    native_tools = ndk / 'toolchains/llvm/prebuilt' / host / 'bin'
    libraries = {}
    with zipfile.ZipFile(ROOT / '.nsh/out/Omasend.apk') as runtime:
        abis = supported_abis(runtime)
    # NSH names the generated Android crate after the app's nshms; read it.
    # NSH 0.10 writes it to .nsh/rust-describe for `nsh package` (.nsh/rust is
    # for test/run/dev), or to a shared ~/.nsh/builds/<id> workspace when the
    # app has only installed nshm; take the one `nsh package` just used.
    builds = Path(os.environ.get('NSH_HOME', str(Path.home() / '.nsh'))) / 'builds'
    candidates = [ROOT / '.nsh/rust-describe', ROOT / '.nsh/rust', *(p.parent for p in builds.glob('*/.used'))]
    used = [path for path in candidates if (path / 'android/Cargo.toml').is_file()]
    if not used:
        raise SystemExit(f'no generated Android crate in {ROOT / ".nsh"} or {builds}')
    workspace = max(used, key=lambda path: (path / 'android/Cargo.toml').stat().st_mtime)
    crate = tomllib.loads((workspace / 'android/Cargo.toml').read_text())
    package, lib = crate['package']['name'], crate['lib']['name']
    for abi, triple in abis.items():
        target = triple.replace('-', '_')
        compiler = native_tools / f'{triple}28-clang'
        build_env = os.environ.copy()
        build_env.update({f'CC_{target}': str(compiler), f'AR_{target}': str(native_tools / 'llvm-ar'),
            f'CARGO_TARGET_{target.upper()}_LINKER': str(compiler), 'CARGO_TARGET_DIR': str(ROOT / 'target'),
            # bindgen (quickjs-jit-sys) must read the NDK's headers, not the host's.
            f'BINDGEN_EXTRA_CLANG_ARGS_{target}': f'--sysroot={native_tools.parent / "sysroot"} --target={triple}28'})
        run('cargo', 'rustc', '--locked', '--manifest-path', workspace / 'Cargo.toml',
            '-p', package, '--target', triple, '--release', '--',
            '-C', 'link-arg=-Wl,-z,max-page-size=16384', env=build_env)
        library = ROOT / f'target/{triple}/release/lib{lib}.so'
        headers = run(native_tools / 'llvm-readelf', '-l', library, capture_output=True, text=True).stdout
        if any(int(line.split()[-1], 16) < 16384 for line in headers.splitlines() if line.strip().startswith('LOAD ')):
            raise SystemExit(f'{abi}: native library is not aligned for 16 KB pages')
        symbols = run(native_tools / 'llvm-nm', '-D', '--defined-only', library, capture_output=True, text=True).stdout
        for symbol in ('Java_com_longbridge_nsh_OmasendActivity_initialize', 'Java_com_longbridge_nsh_OmasendActivity_complete'):
            if symbol not in symbols:
                raise SystemExit(f'{abi}: missing native entry point {symbol}')
        libraries[f'lib/{abi}/libnsh.so'] = library
    metadata = json.loads(run('cargo', 'metadata', '--format-version', '1', '--manifest-path', workspace / 'Cargo.toml',
        capture_output=True, text=True).stdout)
    # NSH 0.10 resolves nsh-platform-android from crates.io (versioned folder), older builds from a git checkout.
    roots = {package['name']: Path(package['manifest_path']).parent for package in metadata['packages']}
    java = roots['nsh-platform-android'] / 'java' if 'nsh-platform-android' in roots else roots['nsh-base'].parent / 'nsh-platform-android/java'
    if not (java / 'com/longbridge/nsh/NshView.java').exists():
        raise SystemExit(f'NSH Android Java sources not found in {java}')
    work = ROOT / '.nsh/android-services'
    shutil.rmtree(work, ignore_errors=True)
    classes = work / 'classes'
    classes.mkdir(parents=True)
    sources = sorted(java.rglob('*.java')) + sorted((ROOT / 'ext/omasend/native/android').rglob('*.java'))
    run('javac', '--release', '17', '-encoding', 'UTF-8', '-classpath', android_jar, '-d', classes, *sources)
    run('jar', 'cf', work / 'classes.jar', '-C', classes, '.')
    run(tools / 'd8', '--min-api', '28', '--lib', android_jar, '--output', work, work / 'classes.jar')
    manifest = work / 'AndroidManifest.xml'
    manifest.write_text('''<manifest xmlns:android="http://schemas.android.com/apk/res/android" package="com.huacnlee.omasend">
    <uses-permission android:name="android.permission.INTERNET" />
    <uses-permission android:name="android.permission.ACCESS_NETWORK_STATE" />
    <uses-permission android:name="android.permission.CHANGE_WIFI_MULTICAST_STATE" />
    <application android:label="Omasend" android:icon="@mipmap/ic_launcher" android:usesCleartextTraffic="true"
        android:extractNativeLibs="false" android:enableOnBackInvokedCallback="true" android:supportsRtl="true"
        android:theme="@android:style/Theme.Material.Light.NoActionBar" android:allowBackup="false">
        <provider android:name="com.longbridge.nsh.OmasendFiles" android:authorities="com.huacnlee.omasend.files"
            android:exported="false" android:grantUriPermissions="true" />
        <activity android:name="com.longbridge.nsh.OmasendActivity" android:exported="true"
            android:windowSoftInputMode="adjustResize"
            android:configChanges="orientation|screenSize|screenLayout|smallestScreenSize|keyboard|keyboardHidden|navigation|uiMode|density|fontScale|locale|layoutDirection">
            <intent-filter><action android:name="android.intent.action.MAIN" /><category android:name="android.intent.category.LAUNCHER" /></intent-filter>
        </activity>
    </application>
</manifest>''')
    icon = work / 'res/mipmap-xxxhdpi/ic_launcher.png'
    icon.parent.mkdir(parents=True)
    shutil.copyfile(ROOT / 'assets/omasend.png', icon)
    compiled = work / 'compiled'
    compiled.mkdir()
    run(tools / 'aapt2', 'compile', icon, '-o', compiled)
    base_apk = work / 'base.apk'
    run(tools / 'aapt2', 'link', '-o', base_apk, '-I', android_jar, '--manifest', manifest,
        '--min-sdk-version', '28', '--target-sdk-version', '35', '--version-code', version_code,
        '--version-name', version, *compiled.glob('*.flat'))
    unaligned = work / 'unaligned.apk'
    with zipfile.ZipFile(unaligned, 'w', zipfile.ZIP_DEFLATED) as output:
        with zipfile.ZipFile(base_apk) as resources:
            for entry in resources.infolist():
                output.writestr(entry.filename, resources.read(entry), compress_type=entry.compress_type)
        output.write(work / 'classes.dex', 'classes.dex')
        with zipfile.ZipFile(ROOT / '.nsh/out/Omasend.apk') as runtime:
            for entry in runtime.infolist():
                if include_runtime_entry(entry.filename):
                    output.writestr(entry.filename, libraries[entry.filename].read_bytes() if entry.filename in libraries else runtime.read(entry), compress_type=zipfile.ZIP_STORED if entry.filename.endswith('.so') else zipfile.ZIP_DEFLATED)
    dist = ROOT / 'dist'
    dist.mkdir(exist_ok=True)
    apk = dist / f'omasend-{version}-android.apk'
    run(tools / 'zipalign', '-P', '16', '-f', '4', unaligned, apk)
    run(tools / 'apksigner', 'sign', '--ks', args.keystore, '--ks-key-alias', args.alias,
        '--ks-pass', 'env:NSH_KEYSTORE_PASSWORD', '--v4-signing-enabled', 'false', apk)
    run(tools / 'apksigner', 'verify', '--verbose', apk)
    run(tools / 'zipalign', '-c', '-P', '16', '4', apk)
    apk.with_name(apk.name + '.sha256').write_text(f'{hashlib.sha256(apk.read_bytes()).hexdigest()}  {apk.name}\n')
    print(f'Packaged: {apk}')


if __name__ == '__main__':
    main()
