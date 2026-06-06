//! 预设模块 Code 常量
//!
//! 糖粒平台 "生活小助手版" 的 18 个预设场景模块 Code。
//! 可在 `ChatRequestBuilder::code()` 中直接使用。

/// 生活小助手版 - 预设模块 Code
pub mod life_assistant {
    /// 居家日常 — 收纳整理、房间功能分区、家具摆放、水电故障、除螨除霉、垃圾分类、物品打包
    pub const HOME_DAILY: &str = "1779364163441-MKYFOv9w-7ea93514";

    /// 手工与修理
    pub const HANDICRAFT_REPAIR: &str = "1779364163441-MKYFOv9w-2c8f7a31";

    /// 个人习惯养成
    pub const HABIT_BUILDING: &str = "1779364163441-MKYFOv9w-5d3b1e49";

    /// 电器/设备检修
    pub const APPLIANCE_REPAIR: &str = "1779364163441-MKYFOv9w-8a1c4f62";

    /// 天气与出行适配
    pub const WEATHER_TRAVEL: &str = "1779364163441-MKYFOv9w-3e7d9b05";

    /// 穿搭（女版）
    pub const OUTFIT_WOMEN: &str = "1779364163441-MKYFOv9w-6b2f0a18";

    /// 出行旅游
    pub const TRAVEL: &str = "1779364163441-MKYFOv9w-9c4d1e27";

    /// 消费与理财
    pub const CONSUMPTION_FINANCE: &str = "1779364163441-MKYFOv9w-2a7f5c36";

    /// 穿衣打扮
    pub const DRESSING_STYLE: &str = "1779364163441-MKYFOv9w-5b0e8d44";

    /// 宠物照料
    pub const PET_CARE: &str = "1779364163441-MKYFOv9w-8d3c1a53";

    /// 绿植养护
    pub const PLANT_CARE: &str = "1779364163441-MKYFOv9w-1f6e9b61";

    /// 情绪调节
    pub const EMOTION_REGULATION: &str = "1779364163441-MKYFOv9w-4c2a0d78";

    /// 身体状况初判
    pub const HEALTH_ASSESSMENT: &str = "1779364163441-MKYFOv9w-7e5d3b86";

    /// 健康运动
    pub const HEALTH_EXERCISE: &str = "1779364163441-MKYFOv9w-0a8f6c94";

    /// 饮食健康
    pub const DIET_HEALTH: &str = "1779364163441-MKYFOv9w-3b1e9d02";

    /// 人与场所识别
    pub const PERSON_PLACE_RECOGNITION: &str = "1779364163441-MKYFOv9w-6c4f2a19";

    /// 人情世故
    pub const SOCIAL_WISDOM: &str = "1779364163441-MKYFOv9w-9d7e5b27";

    /// 人际关系与情感
    pub const RELATIONSHIP_EMOTION: &str = "1779364163441-MKYFOv9w-2f0a8c35";
}

#[cfg(test)]
mod tests {
    use super::life_assistant;

    #[test]
    fn test_module_codes_not_empty() {
        assert!(!life_assistant::HOME_DAILY.is_empty());
        assert!(!life_assistant::EMOTION_REGULATION.is_empty());
        assert!(!life_assistant::RELATIONSHIP_EMOTION.is_empty());
    }
}