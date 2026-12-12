//! A coil saves how it was sized (`size_by`), its typed `height` expression and its
//! `height_measure` (centre-line or overall, #31021), so editing a coil reopens with the chosen
//! Size by choice and height expression and parametric height edits re-evaluate directly. Older
//! designs have none of these fields: they load as `revolutions_and_pitch` with `center_line`
//! height and keep the saved `pitch` and `turns` untouched.
