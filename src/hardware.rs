use serde::Deserialize;
use wmi::{IWbemClassWrapper, WMIConnection};

const WMI_CLASS: &str = "RW_GMWMI";
const CMD_WRITE: u16 = 0xFB00;
const SUB_LED: u16 = 0x0100;
const SUB_POWER: u16 = 0x0300;
const SMI_PACKET_LEN: usize = 32;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PowerMode {
    Performance,
    Gaming,
    Office,
}

impl PowerMode {
    fn firmware_value(self) -> u32 {
        match self {
            Self::Performance => 0,
            Self::Gaming => 1,
            Self::Office => 2,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum LedEffect {
    Off,
    Static,
    Cycle,
    Breathing,
    Rainbow,
}

impl LedEffect {
    pub const ALL: [Self; 5] = [
        Self::Off,
        Self::Static,
        Self::Cycle,
        Self::Breathing,
        Self::Rainbow,
    ];
    pub fn label(self) -> &'static str {
        match self {
            Self::Off => "Kapalı",
            Self::Static => "Sabit",
            Self::Cycle => "Döngü",
            Self::Breathing => "Nefes",
            Self::Rainbow => "Gökkuşağı",
        }
    }
    fn code(self) -> u8 {
        match self {
            Self::Off => 0,
            Self::Static => 1,
            Self::Cycle => 2,
            Self::Breathing => 3,
            Self::Rainbow => 7,
        }
    }
}

#[derive(Clone, Copy)]
pub struct Rgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}
impl Rgb {
    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }
}

#[derive(Deserialize)]
#[allow(non_snake_case)]
struct ComputerSystem {
    Manufacturer: String,
    Model: String,
}

pub struct Hardware {
    connection: Option<WMIConnection>,
    status: String,
}

impl Hardware {
    pub fn connect() -> Self {
        let detected = (|| -> Result<(String, WMIConnection), String> {
            let system =
                WMIConnection::new().map_err(|e| format!("Sistem bilgisi okunamadı: {e}"))?;
            let rows: Vec<ComputerSystem> = system
                .raw_query("SELECT Manufacturer, Model FROM Win32_ComputerSystem")
                .map_err(|e| format!("Sistem bilgisi okunamadı: {e}"))?;
            let machine = rows.first().ok_or("Bilgisayar modeli belirlenemedi")?;
            let identity = format!("{} {}", machine.Manufacturer, machine.Model);
            let identity_upper = identity.to_ascii_uppercase();
            if !identity_upper.contains("CASPER") || !identity_upper.contains("EXCALIBUR G770") {
                return Err(format!("{} algılandı. Donanım güvenliği için yalnızca G770 destekleniyor; komut gönderilmiyor.", identity.trim()));
            }
            let connection = WMIConnection::with_namespace_path("ROOT\\WMI")
                .map_err(|e| format!("WMI bağlantısı açılamadı: {e}"))?;
            let mut instances = connection
                .exec_query(format!("SELECT * FROM {WMI_CLASS}"))
                .map_err(|e| format!("G770 ACPI/WMI arayüzü bulunamadı: {e}"))?;
            if instances.next().is_none() {
                return Err("G770 ACPI/WMI arayüzü bulunamadı; hiçbir ayar değiştirilmedi.".into());
            }
            Ok((identity, connection))
        })();
        match detected {
            Ok((identity, connection)) => Self {
                connection: Some(connection),
                status: format!("Bağlı: {identity}"),
            },
            Err(status) => Self {
                connection: None,
                status,
            },
        }
    }

    pub fn status(&self) -> &str {
        &self.status
    }

    fn send(&self, subfunction: u16, a2: u32, a3: u32) -> Result<(), String> {
        let connection = self
            .connection
            .as_ref()
            .ok_or_else(|| self.status.clone())?;
        let mut query = connection
            .exec_query(format!("SELECT * FROM {WMI_CLASS}"))
            .map_err(|e| format!("WMI sorgusu başarısız: {e}"))?;
        let mut instance: IWbemClassWrapper = query
            .next()
            .ok_or("G770 WMI örneği bulunamadı")?
            .map_err(|e| e.to_string())?;
        // Layout: two u16 command fields followed by seven u32 fields (a2..a6, rev7a..rev7b).
        let mut packet = Vec::with_capacity(SMI_PACKET_LEN);
        packet.extend_from_slice(&CMD_WRITE.to_le_bytes());
        packet.extend_from_slice(&subfunction.to_le_bytes());
        for value in [a2, a3, 0, 0, 0, 0, 0] {
            packet.extend_from_slice(&value.to_le_bytes());
        }
        debug_assert_eq!(packet.len(), SMI_PACKET_LEN);
        instance
            .put_property("BufferBytes", packet)
            .map_err(|e| format!("WMI paketi hazırlanamadı: {e}"))?;
        connection
            .put_instance(&instance)
            .map_err(|e| format!("Firmware komutu reddetti: {e}"))
    }

    pub fn set_power_mode(&self, mode: PowerMode) -> Result<(), String> {
        self.send(SUB_POWER, mode.firmware_value(), 0)
    }

    pub fn set_zone(
        &self,
        zone: usize,
        effect: LedEffect,
        brightness: u8,
        color: Rgb,
    ) -> Result<(), String> {
        let led_id = match zone {
            0 => 5,
            1 => 4,
            2 => 3,
            _ => return Err("Klavye bölgesi geçersiz".into()),
        };
        let level = if effect == LedEffect::Off {
            0
        } else {
            brightness.min(2)
        };
        let packed = (u32::from(effect.code()) << 28)
            | (u32::from(level) << 24)
            | (u32::from(color.r) << 16)
            | (u32::from(color.g) << 8)
            | u32::from(color.b);
        self.send(SUB_LED, led_id, packed)
    }

    pub fn set_all(&self, effect: LedEffect, brightness: u8, color: Rgb) -> Result<(), String> {
        for zone in 0..3 {
            self.set_zone(zone, effect, brightness, color)?;
        }
        Ok(())
    }
}
