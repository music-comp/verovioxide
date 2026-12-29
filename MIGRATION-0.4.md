# Migration to 0.4

Verovio 6.5.0 is the sole supported native source version. Update local
source overrides and remove obsolete font feature flags. Leipzig and
Bravura are bundled together. For additional fonts, use the native
registration routes demonstrated in the sys register_fonts example.
The safe registration interface is planned separately.

The raw editInfo name remains available as an alias of editResponse.
The distinct editStatus reports status. No verified 6.5.0 prebuilt
is available yet. Enable bundled compilation until matching assets exist.

First-party licensing is MIT OR Apache-2.0. Third-party components
retain their respective licences and notices.
