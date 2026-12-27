// OpenAI Model Profiles
// Model specifications sourced from https://models.dev
// These profiles contain realistic context windows, output limits, and capabilities
// for use in simulating LLM API behavior.

use crate::ids::unix_timestamp;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::LazyLock;

/// Capabilities that a model may support
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct ModelCapabilities {
    /// Supports function/tool calling
    #[serde(default)]
    pub function_calling: bool,
    /// Supports vision (image input)
    #[serde(default)]
    pub vision: bool,
    /// Supports JSON mode / structured output
    #[serde(default)]
    pub json_mode: bool,
    /// Extended reasoning capabilities (o-series models)
    #[serde(default)]
    pub reasoning: bool,
}

/// A model profile containing realistic specifications from models.dev
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelProfile {
    /// Model identifier (e.g., "gpt-5")
    pub id: String,
    /// Human-readable model name
    pub name: String,
    /// Organization that owns the model
    pub owned_by: String,
    /// Maximum context window size in tokens
    pub context_window: u32,
    /// Maximum output tokens per request
    pub max_output_tokens: u32,
    /// Unix timestamp when the model was released
    pub created: i64,
    /// Model capabilities
    pub capabilities: ModelCapabilities,
    /// Knowledge cutoff date (`YYYY-MM-DD`, or `YYYY-MM` when the source only
    /// publishes month precision)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub knowledge_cutoff: Option<String>,
}

impl ModelProfile {
    /// Create a new model profile
    pub fn new(
        id: impl Into<String>,
        name: impl Into<String>,
        owned_by: impl Into<String>,
        context_window: u32,
        max_output_tokens: u32,
    ) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            owned_by: owned_by.into(),
            context_window,
            max_output_tokens,
            created: unix_timestamp(),
            capabilities: ModelCapabilities::default(),
            knowledge_cutoff: None,
        }
    }

    /// Builder method to set created timestamp
    pub fn with_created(mut self, timestamp: i64) -> Self {
        self.created = timestamp;
        self
    }

    /// Builder method to set capabilities
    pub fn with_capabilities(mut self, capabilities: ModelCapabilities) -> Self {
        self.capabilities = capabilities;
        self
    }

    /// Builder method to set knowledge cutoff
    pub fn with_knowledge_cutoff(mut self, cutoff: impl Into<String>) -> Self {
        self.knowledge_cutoff = Some(cutoff.into());
        self
    }
}

/// Standard capabilities for GPT-5 series models
fn gpt5_capabilities() -> ModelCapabilities {
    ModelCapabilities {
        function_calling: true,
        vision: true,
        json_mode: true,
        reasoning: true,
    }
}

/// Standard capabilities for GPT-4o series models
fn gpt4o_capabilities() -> ModelCapabilities {
    ModelCapabilities {
        function_calling: true,
        vision: true,
        json_mode: true,
        reasoning: false,
    }
}

/// Standard capabilities for GPT-4 series models
fn gpt4_capabilities() -> ModelCapabilities {
    ModelCapabilities {
        function_calling: true,
        vision: false,
        json_mode: true,
        reasoning: false,
    }
}

/// Standard capabilities for O-series reasoning models
fn o_series_capabilities() -> ModelCapabilities {
    ModelCapabilities {
        function_calling: true,
        vision: true,
        json_mode: true,
        reasoning: true,
    }
}

/// Standard capabilities for Claude models (without extended thinking)
fn claude_capabilities() -> ModelCapabilities {
    ModelCapabilities {
        function_calling: true,
        vision: true,
        json_mode: true,
        reasoning: false,
    }
}

/// Capabilities for Claude models with extended thinking/reasoning
fn claude_reasoning_capabilities() -> ModelCapabilities {
    ModelCapabilities {
        function_calling: true,
        vision: true,
        json_mode: true,
        reasoning: true,
    }
}

/// Standard capabilities for Gemini models
fn gemini_capabilities() -> ModelCapabilities {
    ModelCapabilities {
        function_calling: true,
        vision: true,
        json_mode: true,
        reasoning: false,
    }
}

/// Capabilities for Gemini models with reasoning
fn gemini_reasoning_capabilities() -> ModelCapabilities {
    ModelCapabilities {
        function_calling: true,
        vision: true,
        json_mode: true,
        reasoning: true,
    }
}

/// Capabilities for OpenAI image generation models (gpt-image family).
/// They accept image inputs (vision) but do not do text tool-calling/JSON.
fn image_capabilities() -> ModelCapabilities {
    ModelCapabilities {
        function_calling: false,
        vision: true,
        json_mode: false,
        reasoning: false,
    }
}

/// Standard capabilities for DeepSeek models
fn deepseek_capabilities() -> ModelCapabilities {
    ModelCapabilities {
        function_calling: true,
        vision: false,
        json_mode: true,
        reasoning: false,
    }
}

/// Capabilities for DeepSeek reasoning models
fn deepseek_reasoning_capabilities() -> ModelCapabilities {
    ModelCapabilities {
        function_calling: true,
        vision: false,
        json_mode: true,
        reasoning: true,
    }
}

/// Build the static model registry with profiles from models.dev
fn build_model_registry() -> HashMap<String, ModelProfile> {
    let mut registry = HashMap::new();

    // GPT-5 family (from models.dev)
    // Released August 2025, 400K context window
    let gpt5_models = vec![
        ModelProfile::new("gpt-5", "GPT-5", "openai", 400_000, 128_000)
            .with_created(1754524800) // 2025-08-07
            .with_capabilities(gpt5_capabilities())
            .with_knowledge_cutoff("2024-09-30"),
        ModelProfile::new("gpt-5-pro", "GPT-5 Pro", "openai", 400_000, 272_000)
            .with_created(1759104000) // 2025-09
            .with_capabilities(gpt5_capabilities())
            .with_knowledge_cutoff("2024-09-30"),
        ModelProfile::new("gpt-5-mini", "GPT-5 Mini", "openai", 400_000, 128_000)
            .with_created(1754524800)
            .with_capabilities(gpt5_capabilities())
            .with_knowledge_cutoff("2024-05-30"),
        ModelProfile::new("gpt-5-nano", "GPT-5 Nano", "openai", 400_000, 128_000)
            .with_created(1754524800)
            .with_capabilities(gpt5_capabilities())
            .with_knowledge_cutoff("2024-05-30"),
        ModelProfile::new("gpt-5-codex", "GPT-5 Codex", "openai", 400_000, 128_000)
            .with_created(1754524800)
            .with_capabilities(gpt5_capabilities())
            .with_knowledge_cutoff("2024-09-30"),
        // GPT-5.1 variants
        ModelProfile::new("gpt-5.1", "GPT-5.1", "openai", 400_000, 128_000)
            .with_created(1762387200) // 2025-11-06
            .with_capabilities(gpt5_capabilities())
            .with_knowledge_cutoff("2025-03-31"),
        ModelProfile::new("gpt-5.1-codex", "GPT-5.1 Codex", "openai", 400_000, 128_000)
            .with_created(1762387200)
            .with_capabilities(gpt5_capabilities())
            .with_knowledge_cutoff("2025-03-31"),
        ModelProfile::new(
            "gpt-5.1-codex-mini",
            "GPT-5.1 Codex Mini",
            "openai",
            400_000,
            128_000,
        )
        .with_created(1762387200)
        .with_capabilities(gpt5_capabilities())
        .with_knowledge_cutoff("2025-03-31"),
        ModelProfile::new(
            "gpt-5.1-codex-max",
            "GPT-5.1 Codex Max",
            "openai",
            400_000,
            128_000,
        )
        .with_created(1762387200)
        .with_capabilities(gpt5_capabilities())
        .with_knowledge_cutoff("2025-03-31"),
        // GPT-5.2
        ModelProfile::new("gpt-5.2", "GPT-5.2", "openai", 400_000, 128_000)
            .with_created(1765411200) // 2025-12-11
            .with_capabilities(gpt5_capabilities())
            .with_knowledge_cutoff("2025-08-31"),
        ModelProfile::new("gpt-5.2-pro", "GPT-5.2 Pro", "openai", 400_000, 128_000)
            .with_created(1765411200) // 2025-12-11
            .with_capabilities(gpt5_capabilities())
            .with_knowledge_cutoff("2025-08-31"),
        ModelProfile::new("gpt-5.2-codex", "GPT-5.2 Codex", "openai", 400_000, 128_000)
            .with_created(1765411200) // 2025-12-11
            .with_capabilities(gpt5_capabilities())
            .with_knowledge_cutoff("2025-08-31"),
        // GPT-5.3
        ModelProfile::new("gpt-5.3-codex", "GPT-5.3 Codex", "openai", 400_000, 128_000)
            .with_created(1770249600) // 2026-02-05
            .with_capabilities(gpt5_capabilities())
            .with_knowledge_cutoff("2025-08-31"),
        ModelProfile::new(
            "gpt-5.3-codex-spark",
            "GPT-5.3 Codex Spark",
            "openai",
            128_000,
            32_000,
        )
        .with_created(1770249600) // 2026-02-05
        .with_capabilities(gpt5_capabilities())
        .with_knowledge_cutoff("2025-08-31"),
        ModelProfile::new(
            "gpt-5.3-chat-latest",
            "GPT-5.3 Chat (latest)",
            "openai",
            128_000,
            16_384,
        )
        .with_created(1772496000) // 2026-03-03
        .with_capabilities(gpt4o_capabilities())
        .with_knowledge_cutoff("2025-08-31"),
        // GPT-5.4
        ModelProfile::new("gpt-5.4", "GPT-5.4", "openai", 1_050_000, 128_000)
            .with_created(1772668800) // 2026-03-05
            .with_capabilities(gpt5_capabilities())
            .with_knowledge_cutoff("2025-08-31"),
        ModelProfile::new("gpt-5.4-pro", "GPT-5.4 Pro", "openai", 1_050_000, 128_000)
            .with_created(1772668800) // 2026-03-05
            .with_capabilities(gpt5_capabilities())
            .with_knowledge_cutoff("2025-08-31"),
        ModelProfile::new("gpt-5.4-mini", "GPT-5.4 Mini", "openai", 400_000, 128_000)
            .with_created(1773705600) // 2026-03-17
            .with_capabilities(gpt5_capabilities())
            .with_knowledge_cutoff("2025-08-31"),
        ModelProfile::new("gpt-5.4-nano", "GPT-5.4 Nano", "openai", 400_000, 128_000)
            .with_created(1773705600) // 2026-03-17
            .with_capabilities(gpt5_capabilities())
            .with_knowledge_cutoff("2025-08-31"),
        // GPT-5.5
        ModelProfile::new("gpt-5.5", "GPT-5.5", "openai", 1_050_000, 128_000)
            .with_created(1776902400) // 2026-04-23
            .with_capabilities(gpt5_capabilities())
            .with_knowledge_cutoff("2025-12-01"),
        ModelProfile::new("gpt-5.5-pro", "GPT-5.5 Pro", "openai", 1_050_000, 128_000)
            .with_created(1776902400) // 2026-04-23
            .with_capabilities(gpt5_capabilities())
            .with_knowledge_cutoff("2025-12-01"),
        // GPT-5.6 (Sol = frontier, Terra = balanced, Luna = cost-efficient;
        // bare `gpt-5.6` is the Sol alias)
        ModelProfile::new("gpt-5.6", "GPT-5.6", "openai", 1_050_000, 128_000)
            .with_created(1783555200) // 2026-07-09
            .with_capabilities(gpt5_capabilities())
            .with_knowledge_cutoff("2026-02-16"),
        ModelProfile::new("gpt-5.6-sol", "GPT-5.6 Sol", "openai", 1_050_000, 128_000)
            .with_created(1783555200) // 2026-07-09
            .with_capabilities(gpt5_capabilities())
            .with_knowledge_cutoff("2026-02-16"),
        ModelProfile::new(
            "gpt-5.6-terra",
            "GPT-5.6 Terra",
            "openai",
            1_050_000,
            128_000,
        )
        .with_created(1783555200) // 2026-07-09
        .with_capabilities(gpt5_capabilities())
        .with_knowledge_cutoff("2026-02-16"),
        ModelProfile::new("gpt-5.6-luna", "GPT-5.6 Luna", "openai", 1_050_000, 128_000)
            .with_created(1783555200) // 2026-07-09
            .with_capabilities(gpt5_capabilities())
            .with_knowledge_cutoff("2026-02-16"),
        // GPT-6 family (Astra = most capable tier)
        ModelProfile::new("gpt-6-astra", "GPT-6 Astra", "openai", 1_050_000, 128_000)
            .with_created(1788480000) // 2026-09-04
            .with_capabilities(gpt5_capabilities())
            .with_knowledge_cutoff("2026-04-30"),
        ModelProfile::new("gpt-6-sol", "GPT-6 Sol", "openai", 1_050_000, 128_000)
            .with_created(1790035200) // 2026-09-22
            .with_capabilities(gpt5_capabilities())
            .with_knowledge_cutoff("2026-04-20"),
        ModelProfile::new("gpt-6-luna", "GPT-6 Luna", "openai", 1_050_000, 128_000)
            .with_created(1790035200) // 2026-09-22
            .with_capabilities(gpt5_capabilities())
            .with_knowledge_cutoff("2026-05-18"),
        ModelProfile::new("gpt-6.1-sol", "GPT-6.1 Sol", "openai", 1_050_000, 128_000)
            .with_created(1790640000) // 2026-09-29
            .with_capabilities(gpt5_capabilities())
            .with_knowledge_cutoff("2026-04-30"),
        ModelProfile::new(
            "gpt-6.1-terra",
            "GPT-6.1 Terra",
            "openai",
            1_050_000,
            128_000,
        )
        .with_created(1792972800) // 2026-10-26
        .with_capabilities(gpt5_capabilities())
        .with_knowledge_cutoff("2026-06-01"),
        ModelProfile::new(
            "gpt-6.2-astra",
            "GPT-6.2 Astra",
            "openai",
            1_050_000,
            128_000,
        )
        .with_created(1794873600) // 2026-11-17
        .with_capabilities(gpt5_capabilities())
        .with_knowledge_cutoff("2026-05-18"),
        ModelProfile::new("gpt-6.2-sol", "GPT-6.2 Sol", "openai", 1_050_000, 128_000)
            .with_created(1794873600) // 2026-11-17
            .with_capabilities(gpt5_capabilities())
            .with_knowledge_cutoff("2026-06-01"),
        // GPT-6.3 Astra adds audio input (not modelled by the capability flags)
        ModelProfile::new(
            "gpt-6.3-astra",
            "GPT-6.3 Astra",
            "openai",
            1_050_000,
            128_000,
        )
        .with_created(1796947200) // 2026-12-11
        .with_capabilities(gpt5_capabilities())
        .with_knowledge_cutoff("2026-05-18"),
    ];

    // O-series reasoning models
    let o_series_models = vec![
        ModelProfile::new("o1", "O1", "openai", 200_000, 100_000)
            .with_created(1726099200) // 2024-09-12
            .with_capabilities(o_series_capabilities())
            .with_knowledge_cutoff("2023-10-01"),
        ModelProfile::new("o1-mini", "O1 Mini", "openai", 128_000, 65_536)
            .with_created(1726099200) // 2024-09-12
            .with_capabilities(ModelCapabilities {
                function_calling: false,
                vision: false,
                json_mode: true,
                reasoning: true,
            })
            .with_knowledge_cutoff("2023-10-01"),
        ModelProfile::new("o3", "O3", "openai", 200_000, 100_000)
            .with_created(1765411200) // 2025-12-11
            .with_capabilities(o_series_capabilities())
            .with_knowledge_cutoff("2024-12-31"),
        ModelProfile::new("o3-mini", "O3 Mini", "openai", 200_000, 100_000)
            .with_created(1765411200)
            .with_capabilities(o_series_capabilities())
            .with_knowledge_cutoff("2024-12-31"),
        ModelProfile::new("o4-mini", "O4 Mini", "openai", 200_000, 100_000)
            .with_created(1768003200) // 2026-01-10
            .with_capabilities(o_series_capabilities())
            .with_knowledge_cutoff("2025-06-30"),
    ];

    // GPT-4 family
    let gpt4_models = vec![
        // GPT-4o (May 2024)
        ModelProfile::new("gpt-4o", "GPT-4o", "openai", 128_000, 16_384)
            .with_created(1715558400) // 2024-05-13
            .with_capabilities(gpt4o_capabilities())
            .with_knowledge_cutoff("2023-10-01"),
        ModelProfile::new("gpt-4o-mini", "GPT-4o Mini", "openai", 128_000, 16_384)
            .with_created(1721692800) // 2024-07-23
            .with_capabilities(gpt4o_capabilities())
            .with_knowledge_cutoff("2023-10-01"),
        // GPT-4 Turbo (April 2024)
        ModelProfile::new("gpt-4-turbo", "GPT-4 Turbo", "openai", 128_000, 4_096)
            .with_created(1712620800) // 2024-04-09
            .with_capabilities(gpt4_capabilities())
            .with_knowledge_cutoff("2023-12-01"),
        // GPT-4 (March 2023)
        ModelProfile::new("gpt-4", "GPT-4", "openai", 8_192, 8_192)
            .with_created(1678838400) // 2023-03-15
            .with_capabilities(gpt4_capabilities())
            .with_knowledge_cutoff("2023-04-01"),
        // GPT-4.1 family (April 2025)
        ModelProfile::new("gpt-4.1", "GPT-4.1", "openai", 1_047_576, 32_768)
            .with_created(1744675200) // 2025-04-14
            .with_capabilities(gpt4o_capabilities())
            .with_knowledge_cutoff("2024-06-01"),
        ModelProfile::new("gpt-4.1-mini", "GPT-4.1 Mini", "openai", 1_047_576, 32_768)
            .with_created(1744675200) // 2025-04-14
            .with_capabilities(gpt4o_capabilities())
            .with_knowledge_cutoff("2024-06-01"),
        ModelProfile::new("gpt-4.1-nano", "GPT-4.1 Nano", "openai", 1_047_576, 32_768)
            .with_created(1744675200) // 2025-04-14
            .with_capabilities(gpt4o_capabilities())
            .with_knowledge_cutoff("2024-06-01"),
    ];

    // Claude family (for completeness when using simulator)
    let claude_models = vec![
        // Claude 3.5 Sonnet
        ModelProfile::new(
            "claude-3.5-sonnet",
            "Claude 3.5 Sonnet",
            "anthropic",
            200_000,
            8_192,
        )
        .with_created(1718841600) // 2024-06-20
        .with_capabilities(claude_capabilities())
        .with_knowledge_cutoff("2024-04-01"),
        // Claude 3.7 Sonnet
        ModelProfile::new(
            "claude-3.7-sonnet",
            "Claude 3.7 Sonnet",
            "anthropic",
            200_000,
            64_000,
        )
        .with_created(1740355200) // 2025-02-24
        .with_capabilities(claude_reasoning_capabilities())
        .with_knowledge_cutoff("2024-11-01"),
        // Claude Sonnet 4
        ModelProfile::new(
            "claude-sonnet-4",
            "Claude Sonnet 4",
            "anthropic",
            200_000,
            64_000,
        )
        .with_created(1747958400) // 2025-05-14
        .with_capabilities(claude_capabilities())
        .with_knowledge_cutoff("2025-03-01"),
        // Claude Sonnet 4.5
        ModelProfile::new(
            "claude-sonnet-4.5",
            "Claude Sonnet 4.5",
            "anthropic",
            200_000,
            64_000,
        )
        .with_created(1759104000) // 2025-09-29
        .with_capabilities(claude_reasoning_capabilities())
        .with_knowledge_cutoff("2025-07-31"),
        // Claude Sonnet 4.6
        ModelProfile::new(
            "claude-sonnet-4.6",
            "Claude Sonnet 4.6",
            "anthropic",
            1_000_000,
            64_000,
        )
        .with_created(1771027200) // 2026-02-15
        .with_capabilities(claude_reasoning_capabilities())
        .with_knowledge_cutoff("2025-08-31"),
        // Claude Opus 4
        ModelProfile::new(
            "claude-opus-4",
            "Claude Opus 4",
            "anthropic",
            200_000,
            64_000,
        )
        .with_created(1747958400) // 2025-05-14
        .with_capabilities(claude_capabilities())
        .with_knowledge_cutoff("2025-03-01"),
        // Claude Opus 4.1
        ModelProfile::new(
            "claude-opus-4.1",
            "Claude Opus 4.1",
            "anthropic",
            200_000,
            32_000,
        )
        .with_created(1754352000) // 2025-08-05
        .with_capabilities(claude_reasoning_capabilities())
        .with_knowledge_cutoff("2025-03-31"),
        // Claude Opus 4.5
        ModelProfile::new(
            "claude-opus-4.5",
            "Claude Opus 4.5",
            "anthropic",
            200_000,
            64_000,
        )
        .with_created(1763942400) // 2025-11-24
        .with_capabilities(claude_reasoning_capabilities())
        .with_knowledge_cutoff("2025-03-31"),
        // Claude Opus 4.6
        ModelProfile::new(
            "claude-opus-4.6",
            "Claude Opus 4.6",
            "anthropic",
            1_000_000,
            128_000,
        )
        .with_created(1770249600) // 2026-02-05
        .with_capabilities(claude_reasoning_capabilities())
        .with_knowledge_cutoff("2025-05-31"),
        // Claude Opus 4.7
        ModelProfile::new(
            "claude-opus-4.7",
            "Claude Opus 4.7",
            "anthropic",
            1_000_000,
            128_000,
        )
        .with_created(1776297600) // 2026-04-16
        .with_capabilities(claude_reasoning_capabilities())
        .with_knowledge_cutoff("2026-01-31"),
        // Claude Opus 4.8
        ModelProfile::new(
            "claude-opus-4.8",
            "Claude Opus 4.8",
            "anthropic",
            1_000_000,
            128_000,
        )
        .with_created(1779926400) // 2026-05-28
        .with_capabilities(claude_reasoning_capabilities())
        .with_knowledge_cutoff("2026-01"),
        // Claude Opus 5
        ModelProfile::new(
            "claude-opus-5",
            "Claude Opus 5",
            "anthropic",
            1_000_000,
            128_000,
        )
        .with_created(1784851200) // 2026-07-24
        .with_capabilities(claude_reasoning_capabilities())
        .with_knowledge_cutoff("2026-05"),
        // Claude Opus 5.5
        ModelProfile::new(
            "claude-opus-5.5",
            "Claude Opus 5.5",
            "anthropic",
            1_000_000,
            128_000,
        )
        .with_created(1790035200) // 2026-09-22
        .with_capabilities(claude_reasoning_capabilities())
        .with_knowledge_cutoff("2026-06"),
        // Claude Opus 5.6
        ModelProfile::new(
            "claude-opus-5.6",
            "Claude Opus 5.6",
            "anthropic",
            1_000_000,
            128_000,
        )
        .with_created(1797811200) // 2026-12-21
        .with_capabilities(claude_reasoning_capabilities())
        .with_knowledge_cutoff("2026-10"),
        // Claude Sonnet 5
        ModelProfile::new(
            "claude-sonnet-5",
            "Claude Sonnet 5",
            "anthropic",
            1_000_000,
            128_000,
        )
        .with_created(1782691200) // 2026-06-29
        .with_capabilities(claude_reasoning_capabilities())
        .with_knowledge_cutoff("2026-01-31"),
        // Claude Sonnet 5.5
        ModelProfile::new(
            "claude-sonnet-5.5",
            "Claude Sonnet 5.5",
            "anthropic",
            1_000_000,
            128_000,
        )
        .with_created(1790553600) // 2026-09-28
        .with_capabilities(claude_reasoning_capabilities())
        .with_knowledge_cutoff("2026-06"),
        // Claude Sonnet 5.6
        ModelProfile::new(
            "claude-sonnet-5.6",
            "Claude Sonnet 5.6",
            "anthropic",
            1_000_000,
            128_000,
        )
        .with_created(1797811200) // 2026-12-21
        .with_capabilities(claude_reasoning_capabilities())
        .with_knowledge_cutoff("2026-10"),
        // Claude Haiku 5.5
        ModelProfile::new(
            "claude-haiku-5.5",
            "Claude Haiku 5.5",
            "anthropic",
            1_000_000,
            128_000,
        )
        .with_created(1791331200) // 2026-10-07
        .with_capabilities(claude_reasoning_capabilities())
        .with_knowledge_cutoff("2026-06"),
        // Claude Fable 5 (models.dev publishes no knowledge cutoff)
        ModelProfile::new(
            "claude-fable-5",
            "Claude Fable 5",
            "anthropic",
            1_000_000,
            128_000,
        )
        .with_created(1780790400) // 2026-06-07
        .with_capabilities(claude_reasoning_capabilities()),
        // Claude Fable 5.1 (most capable widely released Claude model)
        ModelProfile::new(
            "claude-fable-5.1",
            "Claude Fable 5.1",
            "anthropic",
            1_000_000,
            128_000,
        )
        .with_created(1788220800) // 2026-09-01
        .with_capabilities(claude_reasoning_capabilities())
        .with_knowledge_cutoff("2026-06"),
        // Claude Fable 5.2 and Claude Mythos 5.2 (same model, Mythos served
        // to verification-program organizations). No published release date;
        // dated by first availability.
        ModelProfile::new(
            "claude-fable-5.2",
            "Claude Fable 5.2",
            "anthropic",
            1_000_000,
            128_000,
        )
        .with_created(1794268800) // 2026-11-10
        .with_capabilities(claude_reasoning_capabilities()),
        ModelProfile::new(
            "claude-mythos-5.2",
            "Claude Mythos 5.2",
            "anthropic",
            1_000_000,
            128_000,
        )
        .with_created(1794268800) // 2026-11-10
        .with_capabilities(claude_reasoning_capabilities()),
        // Claude Haiku 4.5
        ModelProfile::new(
            "claude-haiku-4.5",
            "Claude Haiku 4.5",
            "anthropic",
            200_000,
            64_000,
        )
        .with_created(1760486400) // 2025-10-15
        .with_capabilities(claude_reasoning_capabilities())
        .with_knowledge_cutoff("2025-02-28"),
    ];

    // Gemini family (Google)
    let gemini_models = vec![
        ModelProfile::new(
            "gemini-2.0-flash",
            "Gemini 2.0 Flash",
            "google",
            1_000_000,
            8_192,
        )
        .with_created(1738368000) // 2025-02
        .with_capabilities(gemini_capabilities()),
        ModelProfile::new(
            "gemini-2.5-flash",
            "Gemini 2.5 Flash",
            "google",
            1_000_000,
            65_536,
        )
        .with_created(1735689600) // 2025-01
        .with_capabilities(gemini_capabilities()),
        ModelProfile::new(
            "gemini-2.5-pro",
            "Gemini 2.5 Pro",
            "google",
            1_048_576,
            65_536,
        )
        .with_created(1735689600) // 2025-01
        .with_capabilities(gemini_reasoning_capabilities()),
        ModelProfile::new(
            "gemini-3-pro-preview",
            "Gemini 3 Pro Preview",
            "google",
            1_000_000,
            64_000,
        )
        .with_created(1763424000) // 2025-11-18
        .with_capabilities(gemini_reasoning_capabilities())
        .with_knowledge_cutoff("2025-01-31"),
        ModelProfile::new(
            "gemini-3-flash-preview",
            "Gemini 3 Flash Preview",
            "google",
            1_048_576,
            65_536,
        )
        .with_created(1765929600) // 2025-12-17
        .with_capabilities(gemini_reasoning_capabilities())
        .with_knowledge_cutoff("2025-01-31"),
        ModelProfile::new(
            "gemini-3.1-pro-preview",
            "Gemini 3.1 Pro Preview",
            "google",
            1_048_576,
            65_536,
        )
        .with_created(1771459200) // 2026-02-19
        .with_capabilities(gemini_reasoning_capabilities())
        .with_knowledge_cutoff("2025-01-31"),
        ModelProfile::new(
            "gemini-3.1-flash-lite",
            "Gemini 3.1 Flash Lite",
            "google",
            1_048_576,
            65_536,
        )
        .with_created(1778112000) // 2026-05-07
        .with_capabilities(gemini_reasoning_capabilities())
        .with_knowledge_cutoff("2025-01-31"),
        ModelProfile::new(
            "gemini-3.5-flash",
            "Gemini 3.5 Flash",
            "google",
            1_048_576,
            65_536,
        )
        .with_created(1779148800) // 2026-05-19
        .with_capabilities(gemini_reasoning_capabilities())
        .with_knowledge_cutoff("2025-01"),
        ModelProfile::new(
            "gemini-3.5-flash-lite",
            "Gemini 3.5 Flash Lite",
            "google",
            1_048_576,
            65_536,
        )
        .with_created(1784592000) // 2026-07-21
        .with_capabilities(gemini_reasoning_capabilities())
        .with_knowledge_cutoff("2026-03"),
        ModelProfile::new(
            "gemini-3.6-flash",
            "Gemini 3.6 Flash",
            "google",
            1_048_576,
            65_536,
        )
        .with_created(1784592000) // 2026-07-21
        .with_capabilities(gemini_reasoning_capabilities())
        .with_knowledge_cutoff("2026-03"),
        ModelProfile::new(
            "gemini-3.7-flash",
            "Gemini 3.7 Flash",
            "google",
            1_048_576,
            65_536,
        )
        .with_created(1786579200) // 2026-08-13
        .with_capabilities(gemini_reasoning_capabilities())
        .with_knowledge_cutoff("2026-03"),
        ModelProfile::new(
            "gemini-3.8-flash",
            "Gemini 3.8 Flash",
            "google",
            1_048_576,
            65_536,
        )
        .with_created(1788307200) // 2026-09-02
        .with_capabilities(gemini_reasoning_capabilities()),
        ModelProfile::new(
            "gemini-4-argon",
            "Gemini 4 Argon",
            "google",
            1_048_576,
            65_536,
        )
        .with_created(1791849600) // 2026-10-13
        .with_capabilities(gemini_reasoning_capabilities())
        .with_knowledge_cutoff("2026-03"),
        ModelProfile::new(
            "gemini-4-carbon",
            "Gemini 4 Carbon",
            "google",
            1_048_576,
            65_536,
        )
        .with_created(1794268800) // 2026-11-10
        .with_capabilities(gemini_reasoning_capabilities())
        .with_knowledge_cutoff("2026-03"),
        ModelProfile::new(
            "gemini-4-hydrogen",
            "Gemini 4 Hydrogen",
            "google",
            1_048_576,
            65_536,
        )
        .with_created(1794441600) // 2026-11-12
        .with_capabilities(gemini_reasoning_capabilities())
        .with_knowledge_cutoff("2026-03"),
        ModelProfile::new(
            "gemini-4-neon",
            "Gemini 4 Neon",
            "google",
            1_048_576,
            65_536,
        )
        .with_created(1794960000) // 2026-11-18
        .with_capabilities(gemini_reasoning_capabilities())
        .with_knowledge_cutoff("2026-03"),
    ];

    // Other providers commonly reached through OpenAI-compatible endpoints
    // (xAI, Moonshot, Alibaba, Mistral, Meta). Limits from provider pages.
    let other_models = vec![
        ModelProfile::new("grok-4.7", "Grok 4.7", "xai", 500_000, 500_000)
            .with_created(1789948800) // 2026-09-21
            .with_capabilities(gpt5_capabilities())
            .with_knowledge_cutoff("2026-05"),
        ModelProfile::new("kimi-k3", "Kimi K3", "moonshotai", 1_048_576, 131_072)
            .with_created(1784160000) // 2026-07-16
            .with_capabilities(gpt5_capabilities()),
        ModelProfile::new(
            "kimi-k3.1-pro",
            "Kimi K3.1 Pro",
            "moonshotai",
            1_048_576,
            1_048_576,
        )
        .with_created(1792713600) // 2026-10-23
        .with_capabilities(gpt5_capabilities()),
        ModelProfile::new("qwen3.8-max", "Qwen3.8 Max", "alibaba", 1_000_000, 131_072)
            .with_created(1785715200) // 2026-08-03
            .with_capabilities(gpt5_capabilities()),
        ModelProfile::new("qwen4-max", "Qwen4 Max", "alibaba", 1_000_000, 262_144)
            .with_created(1794787200) // 2026-11-16
            .with_capabilities(gpt5_capabilities()),
        ModelProfile::new(
            "mistral-large-4",
            "Mistral Large 4",
            "mistral",
            524_288,
            262_144,
        )
        .with_created(1791244800) // 2026-10-06
        .with_capabilities(gpt5_capabilities()),
        ModelProfile::new(
            "muse-spark-1.3",
            "Muse Spark 1.3",
            "meta",
            1_048_576,
            1_048_576,
        )
        .with_created(1788307200) // 2026-09-02
        .with_capabilities(gpt5_capabilities()),
    ];

    // DeepSeek family
    let deepseek_models = vec![
        ModelProfile::new(
            "deepseek-chat",
            "DeepSeek Chat (V3)",
            "deepseek",
            128_000,
            8_192,
        )
        .with_created(1719792000) // 2024-07
        .with_capabilities(deepseek_capabilities()),
        ModelProfile::new(
            "deepseek-reasoner",
            "DeepSeek Reasoner (R1)",
            "deepseek",
            128_000,
            128_000,
        )
        .with_created(1735689600) // 2025-01
        .with_capabilities(deepseek_reasoning_capabilities()),
        // DeepSeek V4 (1M context, thinking + non-thinking modes, open weights)
        ModelProfile::new(
            "deepseek-v4-pro",
            "DeepSeek V4 Pro",
            "deepseek",
            1_000_000,
            393_216,
        )
        .with_created(1786492800) // 2026-08-12
        .with_capabilities(deepseek_reasoning_capabilities()),
        ModelProfile::new(
            "deepseek-flash",
            "DeepSeek V4.1 Flash",
            "deepseek",
            1_000_000,
            393_216,
        )
        .with_created(1788998400) // 2026-09-10
        .with_capabilities(ModelCapabilities {
            vision: true,
            ..deepseek_reasoning_capabilities()
        })
        .with_knowledge_cutoff("2025-05"),
        ModelProfile::new(
            "deepseek-v4-flash",
            "DeepSeek V4 Flash",
            "deepseek",
            1_048_576,
            393_216,
        )
        .with_created(1797206400) // 2026-12-14
        .with_capabilities(ModelCapabilities {
            vision: true,
            ..deepseek_reasoning_capabilities()
        })
        .with_knowledge_cutoff("2025-05"),
    ];

    // OpenAI image generation models (gpt-image / "ChatGPT Images" family).
    // context_window is the prompt token limit; max_output_tokens reflects the
    // image token output ceiling rather than text tokens.
    let image_models = vec![
        ModelProfile::new("gpt-image-1", "GPT Image 1", "openai", 32_000, 4_160)
            .with_created(1744761600) // 2025-04-16
            .with_capabilities(image_capabilities())
            .with_knowledge_cutoff("2024-06-30"),
        ModelProfile::new(
            "gpt-image-1-mini",
            "GPT Image 1 Mini",
            "openai",
            32_000,
            4_160,
        )
        .with_created(1744761600) // 2025-04-16
        .with_capabilities(image_capabilities())
        .with_knowledge_cutoff("2024-06-30"),
        ModelProfile::new("gpt-image-1.5", "GPT Image 1.5", "openai", 32_000, 4_160)
            .with_created(1761955200) // 2025-11
            .with_capabilities(image_capabilities())
            .with_knowledge_cutoff("2024-06-30"),
        // models.dev publishes no token limits for gpt-image-2; reuse the
        // gpt-image-1.x prompt/output ceilings.
        ModelProfile::new("gpt-image-2", "GPT Image 2", "openai", 32_000, 4_160)
            .with_created(1776729600) // 2026-04-21
            .with_capabilities(image_capabilities()),
        ModelProfile::new("gpt-image-2.5", "GPT Image 2.5", "openai", 32_000, 4_160)
            .with_created(1788825600) // 2026-09-08
            .with_capabilities(image_capabilities()),
        ModelProfile::new("gpt-image-2.6", "GPT Image 2.6", "openai", 32_000, 4_160)
            .with_created(1793750400) // 2026-11-04
            .with_capabilities(image_capabilities()),
    ];

    // Embedding models: 8192-token inputs, no generated output.
    let embedding_capabilities = ModelCapabilities {
        function_calling: false,
        vision: false,
        json_mode: false,
        reasoning: false,
    };
    let embedding_models = vec![
        ModelProfile::new(
            "text-embedding-3-small",
            "text-embedding-3-small",
            "openai",
            8_192,
            0,
        )
        .with_created(1705953180) // 2024-01-22
        .with_capabilities(embedding_capabilities.clone()),
        ModelProfile::new(
            "text-embedding-3-large",
            "text-embedding-3-large",
            "openai",
            8_192,
            0,
        )
        .with_created(1705953180)
        .with_capabilities(embedding_capabilities.clone()),
        ModelProfile::new(
            "text-embedding-ada-002",
            "text-embedding-ada-002",
            "openai",
            8_192,
            0,
        )
        .with_created(1671217299) // 2022-12-16
        .with_capabilities(embedding_capabilities),
    ];

    // Realtime speech-to-speech models.
    let realtime_models = vec![
        ModelProfile::new("gpt-realtime", "gpt-realtime", "openai", 32_000, 4_096)
            .with_created(1756339200) // 2025-08-28
            .with_capabilities(gpt4o_capabilities()),
        ModelProfile::new(
            "gpt-realtime-mini",
            "gpt-realtime-mini",
            "openai",
            32_000,
            4_096,
        )
        .with_created(1759708800) // 2025-10-06
        .with_capabilities(gpt4o_capabilities()),
    ];

    // Add all models to registry
    for model in gpt5_models
        .into_iter()
        .chain(o_series_models)
        .chain(gpt4_models)
        .chain(claude_models)
        .chain(gemini_models)
        .chain(deepseek_models)
        .chain(other_models)
        .chain(image_models)
        .chain(embedding_models)
        .chain(realtime_models)
    {
        registry.insert(model.id.clone(), model);
    }

    registry
}

/// Static registry of all known model profiles
/// Sourced from <https://models.dev>
pub static MODEL_REGISTRY: LazyLock<HashMap<String, ModelProfile>> =
    LazyLock::new(build_model_registry);

/// Get a model profile by ID
pub fn get_model_profile(model_id: &str) -> Option<&'static ModelProfile> {
    MODEL_REGISTRY.get(model_id)
}

/// Get all available model profiles
pub fn all_model_profiles() -> impl Iterator<Item = &'static ModelProfile> {
    MODEL_REGISTRY.values()
}

/// Get all model IDs sorted alphabetically
pub fn all_model_ids() -> Vec<&'static str> {
    let mut ids: Vec<&str> = MODEL_REGISTRY.keys().map(|s| s.as_str()).collect();
    ids.sort();
    ids
}

/// Determine the owner of a model by ID (fallback for unknown models)
pub fn infer_model_owner(model_id: &str) -> &'static str {
    // First check the registry
    if let Some(profile) = get_model_profile(model_id) {
        // Return a static str by matching known owners
        return match profile.owned_by.as_str() {
            "openai" => "openai",
            "anthropic" => "anthropic",
            "google" => "google",
            "deepseek" => "deepseek",
            _ => "llmsim",
        };
    }

    // Fallback to pattern matching for custom models
    let model_lower = model_id.to_lowercase();
    if model_lower.contains("gpt")
        || model_lower.starts_with("o1")
        || model_lower.starts_with("o3")
        || model_lower.starts_with("o4")
    {
        "openai"
    } else if model_lower.contains("claude") {
        "anthropic"
    } else if model_lower.contains("gemini") {
        "google"
    } else if model_lower.contains("deepseek") {
        "deepseek"
    } else {
        "llmsim"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_december_2026_catalog() {
        for (id, owner, created, output, cutoff) in [
            (
                "gpt-6.2-astra",
                "openai",
                1794873600,
                128_000,
                Some("2026-05-18"),
            ),
            (
                "gpt-6.2-sol",
                "openai",
                1794873600,
                128_000,
                Some("2026-06-01"),
            ),
            (
                "gpt-6.3-astra",
                "openai",
                1796947200,
                128_000,
                Some("2026-05-18"),
            ),
            (
                "claude-opus-5.6",
                "anthropic",
                1797811200,
                128_000,
                Some("2026-10"),
            ),
            (
                "claude-sonnet-5.6",
                "anthropic",
                1797811200,
                128_000,
                Some("2026-10"),
            ),
            (
                "gemini-4-argon",
                "google",
                1791849600,
                65_536,
                Some("2026-03"),
            ),
            (
                "gemini-4-carbon",
                "google",
                1794268800,
                65_536,
                Some("2026-03"),
            ),
            (
                "gemini-4-hydrogen",
                "google",
                1794441600,
                65_536,
                Some("2026-03"),
            ),
            (
                "gemini-4-neon",
                "google",
                1794960000,
                65_536,
                Some("2026-03"),
            ),
            (
                "deepseek-v4-flash",
                "deepseek",
                1797206400,
                393_216,
                Some("2025-05"),
            ),
            ("kimi-k3.1-pro", "moonshotai", 1792713600, 1_048_576, None),
            ("qwen4-max", "alibaba", 1794787200, 262_144, None),
        ] {
            let p = get_model_profile(id).unwrap_or_else(|| panic!("{id} should exist"));
            assert_eq!(p.owned_by, owner, "{id}");
            assert_eq!(p.created, created, "{id}");
            assert_eq!(p.max_output_tokens, output, "{id}");
            assert_eq!(p.knowledge_cutoff.as_deref(), cutoff, "{id}");
            assert!(p.capabilities.reasoning, "{id}");
            assert!(p.capabilities.function_calling, "{id}");
            if ["openai", "anthropic", "google", "deepseek"].contains(&owner) {
                assert_eq!(infer_model_owner(id), owner, "{id}");
            }
        }
        assert_eq!(
            get_model_profile("gpt-6.3-astra").unwrap().context_window,
            1_050_000
        );
        assert_eq!(
            get_model_profile("qwen4-max").unwrap().context_window,
            1_000_000
        );
        assert!(
            get_model_profile("deepseek-v4-flash")
                .unwrap()
                .capabilities
                .vision
        );
    }

    #[test]
    fn test_late_2026_catalog() {
        for (id, owner) in [
            ("gpt-6.1-terra", "openai"),
            ("claude-fable-5.2", "anthropic"),
            ("claude-mythos-5.2", "anthropic"),
            ("gemini-4-argon", "google"),
            ("grok-4.7", "xai"),
            ("kimi-k3", "moonshotai"),
            ("qwen3.8-max", "alibaba"),
            ("mistral-large-4", "mistral"),
            ("muse-spark-1.3", "meta"),
            ("gpt-image-2.5", "openai"),
            ("gpt-image-2.6", "openai"),
        ] {
            let profile = get_model_profile(id).unwrap_or_else(|| panic!("{id} missing"));
            assert_eq!(profile.owned_by, owner, "{id}");
        }
    }

    #[test]
    fn test_model_registry_populated() {
        assert!(!MODEL_REGISTRY.is_empty());
        assert!(MODEL_REGISTRY.len() >= 20);
    }

    #[test]
    fn test_gpt5_profile() {
        let profile = get_model_profile("gpt-5").expect("gpt-5 should exist");
        assert_eq!(profile.id, "gpt-5");
        assert_eq!(profile.owned_by, "openai");
        assert_eq!(profile.context_window, 400_000);
        assert_eq!(profile.max_output_tokens, 128_000);
        assert!(profile.capabilities.reasoning);
        assert!(profile.capabilities.function_calling);
        assert!(profile.capabilities.vision);
    }

    #[test]
    fn test_gpt4o_profile() {
        let profile = get_model_profile("gpt-4o").expect("gpt-4o should exist");
        assert_eq!(profile.context_window, 128_000);
        assert_eq!(profile.max_output_tokens, 16_384);
        assert!(!profile.capabilities.reasoning);
    }

    #[test]
    fn test_o_series_profile() {
        let profile = get_model_profile("o3").expect("o3 should exist");
        assert_eq!(profile.owned_by, "openai");
        assert!(profile.capabilities.reasoning);
    }

    #[test]
    fn test_claude_profile() {
        let profile = get_model_profile("claude-opus-4.5").expect("claude-opus-4.5 should exist");
        assert_eq!(profile.owned_by, "anthropic");
        assert_eq!(profile.context_window, 200_000);
    }

    #[test]
    fn test_claude_opus_4_6_profile() {
        let profile = get_model_profile("claude-opus-4.6").expect("claude-opus-4.6 should exist");
        assert_eq!(profile.owned_by, "anthropic");
        assert_eq!(profile.context_window, 1_000_000);
        assert_eq!(profile.max_output_tokens, 128_000);
        assert!(profile.capabilities.reasoning);
        assert_eq!(profile.knowledge_cutoff.as_deref(), Some("2025-05-31"));
    }

    #[test]
    fn test_claude_opus_4_7_profile() {
        let profile = get_model_profile("claude-opus-4.7").expect("claude-opus-4.7 should exist");
        assert_eq!(profile.owned_by, "anthropic");
        assert_eq!(profile.context_window, 1_000_000);
        assert_eq!(profile.max_output_tokens, 128_000);
        assert!(profile.capabilities.reasoning);
        assert_eq!(profile.knowledge_cutoff.as_deref(), Some("2026-01-31"));
    }

    #[test]
    fn test_claude_opus_4_8_profile() {
        let profile = get_model_profile("claude-opus-4.8").expect("claude-opus-4.8 should exist");
        assert_eq!(profile.owned_by, "anthropic");
        assert_eq!(profile.context_window, 1_000_000);
        assert_eq!(profile.max_output_tokens, 128_000);
        assert!(profile.capabilities.reasoning);
        assert_eq!(profile.created, 1779926400); // 2026-05-28
        assert_eq!(profile.knowledge_cutoff.as_deref(), Some("2026-01"));
    }

    #[test]
    fn test_claude_5_family_profiles() {
        for (id, cutoff) in [
            ("claude-opus-5", Some("2026-05")),
            ("claude-opus-5.5", Some("2026-06")),
            ("claude-sonnet-5", Some("2026-01-31")),
            ("claude-sonnet-5.5", Some("2026-06")),
            ("claude-haiku-5.5", Some("2026-06")),
            ("claude-fable-5", None),
            ("claude-fable-5.1", Some("2026-06")),
        ] {
            let profile = get_model_profile(id).unwrap_or_else(|| panic!("{id} should exist"));
            assert_eq!(profile.owned_by, "anthropic", "{id}");
            assert_eq!(profile.context_window, 1_000_000, "{id}");
            assert_eq!(profile.max_output_tokens, 128_000, "{id}");
            assert!(profile.capabilities.reasoning, "{id}");
            assert!(profile.capabilities.vision, "{id}");
            assert_eq!(profile.knowledge_cutoff.as_deref(), cutoff, "{id}");
        }
    }

    #[test]
    fn test_gpt_5_6_and_gpt_6_profiles() {
        for (id, created, cutoff) in [
            ("gpt-5.6", 1783555200, "2026-02-16"),
            ("gpt-5.6-sol", 1783555200, "2026-02-16"),
            ("gpt-5.6-terra", 1783555200, "2026-02-16"),
            ("gpt-5.6-luna", 1783555200, "2026-02-16"),
            ("gpt-6-astra", 1788480000, "2026-04-30"),
            ("gpt-6-sol", 1790035200, "2026-04-20"),
            ("gpt-6-luna", 1790035200, "2026-05-18"),
            ("gpt-6.1-sol", 1790640000, "2026-04-30"),
        ] {
            let profile = get_model_profile(id).unwrap_or_else(|| panic!("{id} should exist"));
            assert_eq!(profile.owned_by, "openai", "{id}");
            assert_eq!(profile.context_window, 1_050_000, "{id}");
            assert_eq!(profile.max_output_tokens, 128_000, "{id}");
            assert_eq!(profile.created, created, "{id}");
            assert_eq!(profile.capabilities, gpt5_capabilities(), "{id}");
            assert_eq!(profile.knowledge_cutoff.as_deref(), Some(cutoff), "{id}");
        }
    }

    #[test]
    fn test_gpt_image_2_profile() {
        let profile = get_model_profile("gpt-image-2").expect("gpt-image-2 should exist");
        assert_eq!(profile.owned_by, "openai");
        assert_eq!(profile.capabilities, image_capabilities());
        assert_eq!(profile.created, 1776729600); // 2026-04-21
    }

    #[test]
    fn test_new_gemini_flash_profiles() {
        for id in [
            "gemini-3.5-flash",
            "gemini-3.5-flash-lite",
            "gemini-3.6-flash",
            "gemini-3.7-flash",
            "gemini-3.8-flash",
        ] {
            let profile = get_model_profile(id).unwrap_or_else(|| panic!("{id} should exist"));
            assert_eq!(profile.owned_by, "google", "{id}");
            assert_eq!(profile.context_window, 1_048_576, "{id}");
            assert_eq!(profile.max_output_tokens, 65_536, "{id}");
            assert!(profile.capabilities.reasoning, "{id}");
        }
        assert_eq!(
            get_model_profile("gemini-3.8-flash")
                .unwrap()
                .knowledge_cutoff,
            None
        );
    }

    #[test]
    fn test_deepseek_v4_profiles() {
        let pro = get_model_profile("deepseek-v4-pro").expect("deepseek-v4-pro should exist");
        assert_eq!(pro.context_window, 1_000_000);
        assert_eq!(pro.max_output_tokens, 393_216);
        assert!(pro.capabilities.reasoning);
        assert!(!pro.capabilities.vision);

        let flash = get_model_profile("deepseek-flash").expect("deepseek-flash should exist");
        assert_eq!(flash.name, "DeepSeek V4.1 Flash");
        assert!(flash.capabilities.reasoning);
        assert!(flash.capabilities.vision);
        assert_eq!(flash.knowledge_cutoff.as_deref(), Some("2025-05"));
    }

    #[test]
    fn test_claude_sonnet_4_6_profile() {
        let profile =
            get_model_profile("claude-sonnet-4.6").expect("claude-sonnet-4.6 should exist");
        assert_eq!(profile.owned_by, "anthropic");
        assert_eq!(profile.context_window, 1_000_000);
        assert_eq!(profile.max_output_tokens, 64_000);
        assert!(profile.capabilities.reasoning);
        assert_eq!(profile.knowledge_cutoff.as_deref(), Some("2025-08-31"));
    }

    #[test]
    fn test_gpt_5_3_codex_profile() {
        let profile = get_model_profile("gpt-5.3-codex").expect("gpt-5.3-codex should exist");
        assert_eq!(profile.owned_by, "openai");
        assert_eq!(profile.context_window, 400_000);
        assert_eq!(profile.max_output_tokens, 128_000);
        assert!(profile.capabilities.reasoning);
        assert_eq!(profile.knowledge_cutoff.as_deref(), Some("2025-08-31"));
    }

    #[test]
    fn test_gpt_5_3_codex_spark_profile() {
        let profile =
            get_model_profile("gpt-5.3-codex-spark").expect("gpt-5.3-codex-spark should exist");
        assert_eq!(profile.owned_by, "openai");
        assert_eq!(profile.context_window, 128_000);
        assert_eq!(profile.max_output_tokens, 32_000);
        assert!(profile.capabilities.reasoning);
    }

    #[test]
    fn test_gpt_5_4_profile() {
        let profile = get_model_profile("gpt-5.4").expect("gpt-5.4 should exist");
        assert_eq!(profile.owned_by, "openai");
        assert_eq!(profile.context_window, 1_050_000);
        assert_eq!(profile.max_output_tokens, 128_000);
        assert_eq!(profile.knowledge_cutoff.as_deref(), Some("2025-08-31"));
        assert!(profile.capabilities.reasoning);
    }

    #[test]
    fn test_gpt_5_5_profile() {
        let profile = get_model_profile("gpt-5.5").expect("gpt-5.5 should exist");
        assert_eq!(profile.owned_by, "openai");
        assert_eq!(profile.context_window, 1_050_000);
        assert_eq!(profile.max_output_tokens, 128_000);
        assert_eq!(profile.knowledge_cutoff.as_deref(), Some("2025-12-01"));
        assert!(profile.capabilities.reasoning);
    }

    #[test]
    fn test_infer_model_owner() {
        assert_eq!(infer_model_owner("gpt-5"), "openai");
        assert_eq!(infer_model_owner("claude-opus-4.5"), "anthropic");
        assert_eq!(infer_model_owner("o3-mini"), "openai");
        assert_eq!(infer_model_owner("o1"), "openai");
        assert_eq!(infer_model_owner("gemini-2.5-pro"), "google");
        assert_eq!(infer_model_owner("deepseek-chat"), "deepseek");
        assert_eq!(infer_model_owner("custom-model"), "llmsim");
    }

    #[test]
    fn test_gpt5_pro_profile() {
        let profile = get_model_profile("gpt-5-pro").expect("gpt-5-pro should exist");
        assert_eq!(profile.owned_by, "openai");
        assert_eq!(profile.max_output_tokens, 272_000);
        assert!(profile.capabilities.reasoning);
    }

    #[test]
    fn test_gpt4_1_mini_profile() {
        let profile = get_model_profile("gpt-4.1-mini").expect("gpt-4.1-mini should exist");
        assert_eq!(profile.owned_by, "openai");
        assert_eq!(profile.context_window, 1_047_576);
    }

    #[test]
    fn test_gemini_profile() {
        let profile = get_model_profile("gemini-2.5-pro").expect("gemini-2.5-pro should exist");
        assert_eq!(profile.owned_by, "google");
        assert_eq!(profile.context_window, 1_048_576);
        assert!(profile.capabilities.reasoning);
    }

    #[test]
    fn test_gemini_3_1_flash_lite_profile() {
        let profile =
            get_model_profile("gemini-3.1-flash-lite").expect("gemini-3.1-flash-lite should exist");
        assert_eq!(profile.owned_by, "google");
        assert_eq!(profile.context_window, 1_048_576);
        assert_eq!(profile.max_output_tokens, 65_536);
        assert!(profile.capabilities.reasoning);
    }

    #[test]
    fn test_deepseek_profile() {
        let profile =
            get_model_profile("deepseek-reasoner").expect("deepseek-reasoner should exist");
        assert_eq!(profile.owned_by, "deepseek");
        assert!(profile.capabilities.reasoning);
    }

    #[test]
    fn test_o1_profile() {
        let profile = get_model_profile("o1").expect("o1 should exist");
        assert_eq!(profile.owned_by, "openai");
        assert!(profile.capabilities.reasoning);
    }

    #[test]
    fn test_all_model_ids_sorted() {
        let ids = all_model_ids();
        let mut sorted = ids.clone();
        sorted.sort();
        assert_eq!(ids, sorted);
    }

    #[test]
    fn test_model_capabilities_serialize() {
        let caps = gpt5_capabilities();
        let json = serde_json::to_string(&caps).unwrap();
        assert!(json.contains("\"function_calling\":true"));
        assert!(json.contains("\"reasoning\":true"));
    }

    #[test]
    fn test_model_profile_serialize() {
        let profile = get_model_profile("gpt-5").unwrap();
        let json = serde_json::to_string(profile).unwrap();
        assert!(json.contains("\"context_window\":400000"));
        assert!(json.contains("\"max_output_tokens\":128000"));
        assert!(json.contains("\"knowledge_cutoff\""));
    }
}
