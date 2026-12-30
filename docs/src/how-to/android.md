# Run and publish on Android

A project that has **Mobile** among its platforms runs on a phone, a tablet or the
Android emulator, from the same forms and the same code.

## Prepare the computer

1. Open **Help > Check Environment**. The Android part says what is missing, and installs it.
2. On the phone or tablet, turn on **USB debugging** in the developer options, plug it in,
   and accept the question it asks. To use the emulator, create one device in Android Studio.

## Run

1. Next to the Run button, choose the device.
2. Press **Run**. The first build compiles everything for Android and takes minutes; the
   next ones only what changed.

Run makes a debug version: it is quick to build, and slower than the one you publish.

## Publish

1. In **Project Options**, give the program its title and its icon.
2. Write its version in `Cargo.toml`. Android only updates a program to a greater version.
3. Choose **Project > Publish for Android**.

The package is written to `<project>/dist-android/<name>-<version>.apk`, for the phones and
tablets with a 64-bit ARM processor, Android 8 or later. Send the file to the device and
open it there: Android asks once whether it may install programs from where the file came.

It is signed with a key that is for testing. A store asks for your own key, and that step is
done outside the IDE.

## Ask for the camera and other permissions

The package asks for the internet and nothing else. Name what more the program uses, as
Android calls it, in its `Cargo.toml`:

```toml
[package.metadata.crawrad]
android-permissions = ["CAMERA"]
```

## Where the data goes

`crawrad_runtime::data_dir::data_dir` gives the program a folder of its own on the phone. A SQLite
database in it stays when the program is updated, and goes when it is uninstalled.
