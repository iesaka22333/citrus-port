use crate::serial::error::SerialError;

/// 串口连接参数，与 UI 中的字符串选项一一对应。
///
/// UI 侧传字符串（便于国际化与下拉框展示），后端在打开端口前统一经
/// [`SerialConfig::from_strings`] 转换为 `serialport` 库的强类型枚举。
#[derive(Debug, Clone)]
pub struct SerialConfig {
    /// 实际端口名，如 "COM3"、"/dev/ttyUSB0"（不是 UI 上的展示文本）。
    pub port: String,
    /// 波特率，必须大于 0。
    pub baud_rate: u32,
    /// 数据位（5/6/7/8）。
    pub data_bits: serialport::DataBits,
    /// 校验位（None/Even/Odd）。
    pub parity: serialport::Parity,
    /// 停止位（1/2）。
    pub stop_bits: serialport::StopBits,
    /// 流控方式：无 / 软件 XON-XOFF / 硬件 RTS-CTS。
    pub flow_control: serialport::FlowControl,
}

impl SerialConfig {
    /// 根据 UI 提供的字符串选项构造配置，转换失败时返回明确错误而不是 panic。
    ///
    /// 支持的字符串（与 `ui/app-window.slint` 的下拉选项严格一致）：
    /// - `data_bits`：`"5" | "6" | "7" | "8"`
    /// - `parity`：`"None" | "Even" | "Odd"`
    /// - `stop_bits`：`"1" | "2"`
    /// - `flow_control`：`"None" | "Software (XON/XOFF)" | "Hardware (RTS/CTS)"`
    ///
    /// 端口名只做首尾空白裁剪；空串返回 [`SerialError::EmptyPort`]。
    #[allow(clippy::too_many_arguments)]
    pub fn from_strings(
        port: String,
        baud_rate: &str,
        data_bits: &str,
        parity: &str,
        stop_bits: &str,
        flow_control: &str,
    ) -> Result<Self, SerialError> {
        // 端口名允许用户手填，因此只裁剪首尾空白，不按空格切分路径。
        let port = port.trim().to_string();
        if port.is_empty() {
            return Err(SerialError::EmptyPort);
        }

        // 波特率由文本框/下拉框提供，解析失败时回传原始字符串便于定位输入错误。
        let baud_rate = baud_rate
            .trim()
            .parse::<u32>()
            .map_err(|_| SerialError::InvalidBaudRate(baud_rate.to_string()))?;
        // 波特率 0 无意义，在配置层直接拒绝。
        if baud_rate == 0 {
            return Err(SerialError::InvalidBaudRate(baud_rate.to_string()));
        }

        // 数据位：映射到 serialport 的枚举，未知值直接报错。
        let data_bits = match data_bits {
            "5" => serialport::DataBits::Five,
            "6" => serialport::DataBits::Six,
            "7" => serialport::DataBits::Seven,
            "8" => serialport::DataBits::Eight,
            other => return Err(SerialError::InvalidDataBits(other.to_string())),
        };

        // 校验位：仅支持三值。Mark/Space 已不在 UI 选项中，这里保留显式
        // 分支作为防御——当前 serialport 库无法表达它们，直接报错而不是近似匹配。
        let parity = match parity {
            "None" => serialport::Parity::None,
            "Even" => serialport::Parity::Even,
            "Odd" => serialport::Parity::Odd,
            // serialport 4.x 的 Parity 枚举仅支持 None/Even/Odd，
            // Mark/Space 在此库中不可用，返回明确错误而非静默映射。
            "Mark" => {
                return Err(SerialError::InvalidParity(
                    "Mark（当前 serialport 库不支持）".to_string(),
                ));
            }
            "Space" => {
                return Err(SerialError::InvalidParity(
                    "Space（当前 serialport 库不支持）".to_string(),
                ));
            }
            other => return Err(SerialError::InvalidParity(other.to_string())),
        };

        // 停止位：跨平台库只有 One/Two 两个变体。
        let stop_bits = match stop_bits {
            "1" => serialport::StopBits::One,
            "2" => serialport::StopBits::Two,
            other => return Err(SerialError::InvalidStopBits(other.to_string())),
        };

        // 流控：字符串需与 UI 下拉框选项完全一致（含空格与括号）。
        let flow_control = match flow_control {
            "None" => serialport::FlowControl::None,
            "Software (XON/XOFF)" => serialport::FlowControl::Software,
            "Hardware (RTS/CTS)" => serialport::FlowControl::Hardware,
            other => return Err(SerialError::InvalidFlowControl(other.to_string())),
        };

        Ok(SerialConfig {
            port,
            baud_rate,
            data_bits,
            parity,
            stop_bits,
            flow_control,
        })
    }
}
