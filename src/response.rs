/// Parsed 7-byte response (RESP1..RESP7) from FM_RSQ_STATUS
/// (Excludes the initial STATUS byte; pass the 7 payload bytes following STATUS).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct FmRsqStatusResponse {
    // --- RESP1 ---
    /// RESP1[7] (BLENDINT): Blend Detect Interrupt (1 = Blend goes above or below threshold).
    pub blend_int: bool,
    /// RESP1[5] (MULTHINT): Multipath Detect High (Si474x, Si4706-C30+, Si4704/05/30/31/34/35/84/85-D50+).
    pub mult_high_int: bool,
    /// RESP1[4] (MULTLINT): Multipath Detect Low (Si474x, Si4706-C30+, Si4704/05/30/31/34/35/84/85-D50+).
    pub mult_low_int: bool,
    /// RESP1[3] (SNRHINT): SNR Detect High (1 = Received SNR exceeded high threshold).
    pub snr_high_int: bool,
    /// RESP1[2] (SNRLINT): SNR Detect Low (1 = Received SNR fell below low threshold).
    pub snr_low_int: bool,
    /// RESP1[1] (RSSIHINT): RSSI Detect High (1 = RSSI exceeded high threshold).
    pub rssi_high_int: bool,
    /// RESP1[0] (RSSILINT): RSSI Detect Low (1 = RSSI fell below low threshold).
    pub rssi_low_int: bool,

    // --- RESP2 ---
    /// RESP2[3] (SMUTE): Soft Mute Indicator (true = soft mute is engaged).
    pub soft_mute: bool,
    /// RESP2[1] (AFCRL): AFC Rail Indicator (true = AFC rails).
    pub afc_rail: bool,
    /// RESP2[0] (VALID): Valid Channel (true = channel is currently valid and would be found during Seek).
    pub valid: bool,

    // --- RESP3 ---
    /// RESP3[7] (PILOT): Stereo Pilot Indicator (true = stereo pilot present).
    pub pilot: bool,
    /// RESP3[6:0] (STBLEND): Stereo Blend Indicator in % (100 = full stereo, 0 = full mono).
    pub stereo_blend: u8,

    // --- RESP4 ---
    /// RESP4[7:0] (RSSI): Received Signal Strength Indicator (0–127 dBµV).
    pub rssi: u8,

    // --- RESP5 ---
    /// RESP5[7:0] (SNR): Signal-to-Noise Ratio metric (0–127 dB).
    pub snr: u8,

    // --- RESP6 ---
    /// RESP6[7:0] (MULT): Current multipath metric (0 = no multipath, 100 = full multipath).
    pub multipath: u8,

    // --- RESP7 ---
    /// RESP7[7:0] (FREQOFF): Signed frequency offset (kHz).
    pub freq_offset: i8,
}

impl FmRsqStatusResponse {
    /// Parses the 7 response bytes (RESP1 through RESP7) returned after the STATUS byte.
    pub fn from_bytes(bytes: [u8; 7]) -> Self {
        let [resp1, resp2, resp3, resp4, resp5, resp6, resp7] = bytes;

        Self {
            // RESP1
            blend_int: (resp1 & (1 << 7)) != 0,
            mult_high_int: (resp1 & (1 << 5)) != 0,
            mult_low_int: (resp1 & (1 << 4)) != 0,
            snr_high_int: (resp1 & (1 << 3)) != 0,
            snr_low_int: (resp1 & (1 << 2)) != 0,
            rssi_high_int: (resp1 & (1 << 1)) != 0,
            rssi_low_int: (resp1 & (1 << 0)) != 0,

            // RESP2
            soft_mute: (resp2 & (1 << 3)) != 0,
            afc_rail: (resp2 & (1 << 1)) != 0,
            valid: (resp2 & (1 << 0)) != 0,

            // RESP3
            pilot: (resp3 & (1 << 7)) != 0,
            stereo_blend: resp3 & 0x7F,

            // RESP4 - RESP7
            rssi: resp4,
            snr: resp5,
            multipath: resp6,
            freq_offset: resp7 as i8,
        }
    }
}
