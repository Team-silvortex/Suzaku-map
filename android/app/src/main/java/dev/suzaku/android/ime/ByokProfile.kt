package dev.suzaku.android.ime

import java.net.URI

/** Wire choices are independent of both the service address and the model ID. */
internal enum class ByokFormat(val id: String, val label: Int, val family: Family = Family.FIXED) {
    COMPATIBLE("openai-compatible", R.string.byok_compatible),
    NO_REASONING("chat-completions", R.string.byok_standard),
    LOW("chat-completions-low", R.string.byok_low, Family.CHAT),
    PROVIDER("chat-completions-provider", R.string.byok_provider),
    MEDIUM("chat-completions-medium", R.string.byok_medium, Family.CHAT),
    HIGH("chat-completions-high", R.string.byok_high, Family.CHAT),
    EXTRA("chat-completions-xhigh", R.string.byok_extra, Family.CHAT),
    COMPAT_NONE("compatible-none", R.string.byok_compat_none, Family.COMPAT),
    COMPAT_LOW("compatible-low", R.string.byok_compat_low, Family.COMPAT),
    COMPAT_HIGH("compatible-high", R.string.byok_compat_high, Family.COMPAT);

    enum class Family { FIXED, CHAT, COMPAT }
    val adjustable get() = family != Family.FIXED

    companion object {
        fun find(id: String) = entries.firstOrNull { it.id == id }
    }
}

/** Absent options are accepted only for a complete pre-tuning grant.
 * Corrupt or partial settings cannot turn a manual grant into automatic. */
internal data class TypingOptions(
    val waitMs: Long = 5_000,
    val choices: Int = 3,
    val automatic: Boolean = true,
) {
    val valid get() = waitMs in waits && choices in 1..3

    companion object {
        val waits = listOf(3_000L, 5_000L, 12_000L)
        fun from(saved: Map<String, *>): TypingOptions? {
            if ("typing_version" !in saved && "wait_ms" !in saved &&
                "choices" !in saved && "automatic" !in saved
            ) return TypingOptions()
            if (saved["typing_version"] != 1) return null
            return TypingOptions(
                saved["wait_ms"] as? Long ?: return null,
                saved["choices"] as? Int ?: return null,
                saved["automatic"] as? Boolean ?: return null,
            ).takeIf { it.valid }
        }
    }
}

internal enum class SmartLevel(
    val code: String, val label: Int, val waitMs: Long, val choices: Int,
    val format: ByokFormat, private val compatible: ByokFormat,
) {
    QUICK("quick", R.string.tune_quick, 3_000, 2, ByokFormat.LOW, ByokFormat.COMPAT_NONE),
    BALANCED("balanced", R.string.tune_balanced, 5_000, 3, ByokFormat.LOW, ByokFormat.COMPAT_LOW),
    DEEP("deep", R.string.tune_deep, 12_000, 3, ByokFormat.HIGH, ByokFormat.COMPAT_HIGH);

    fun applyTo(current: ByokFormat) = when (current.family) {
        ByokFormat.Family.CHAT -> format
        ByokFormat.Family.COMPAT -> compatible
        ByokFormat.Family.FIXED -> current
    }
}

internal data class ByokProfile(
    val model: String,
    val protocol: String = ByokFormat.COMPATIBLE.id,
    val typing: TypingOptions = TypingOptions(),
) {
    val format get() = ByokFormat.find(protocol)
    val valid get() = AssistantAccess.validModel(model) && format != null && typing.valid

    // Presets never change provider, model, trigger permission or wire family.
    // A service without a reasoning parameter still benefits from the time and
    // alternative limits. Its UI reports that distinction explicitly.
    fun tune(level: SmartLevel) = copy(
        protocol = format?.let { level.applyTo(it).id } ?: protocol,
        typing = typing.copy(waitMs = level.waitMs, choices = level.choices),
    )

    fun forChat() = copy(typing = TypingOptions())
    val level get() = SmartLevel.entries.firstOrNull { tune(it) == this }

    companion object {
        fun from(grant: AssistantAccess.Grant) = ByokProfile(grant.model, grant.protocol, grant.typing)

        // Only expand an unambiguous /v1 base. Custom paths (including a
        // provider's own version scheme) and existing sealed records are exact.
        fun endpoint(raw: String): String? {
            val url = raw.trim()
            if (!ModelCredential.validEndpoint(url)) return null
            val path = URI(url).rawPath.removeSuffix("/")
            val target = if (path.endsWith("/v1")) url.removeSuffix("/") + "/chat/completions" else url
            return target.takeIf(ModelCredential::validEndpoint)
        }
    }
}

/** Optional form shortcuts. These are never consulted by either request path. */
internal object ByokExamples {
    const val OPENAI = "https://api.openai.com/v1/chat/completions"
    const val DEEPSEEK = "https://api.deepseek.com/chat/completions"
    // Pick an everyday starter independently of the order of the example
    // buttons. This is only used for a new, unconfigured OpenAI service.
    private const val STARTER = "gpt-6.1-terra"
    val models = listOf(STARTER, "gpt-6.1-sol", "gpt-6-astra")
    fun example(id: String = STARTER) = ByokProfile(id, SmartLevel.BALANCED.format.id)
}

/** Suggested values for setup only. Editing the form never edits a grant. */
internal enum class ByokTemplate(
    val button: Int, val endpoint: String?, val help: Int, val models: List<String>, val initial: ByokProfile,
    private val chatStarter: ByokFormat? = null,
) {
    OPENAI(R.id.providerOpenAI, ByokExamples.OPENAI, R.string.byok_openai_help,
        ByokExamples.models, ByokExamples.example(), ByokFormat.MEDIUM),
    DEEPSEEK(R.id.providerDeepSeek, ByokExamples.DEEPSEEK, R.string.byok_deepseek_help,
        listOf("deepseek-flash", "deepseek-v4-pro"), ByokProfile("deepseek-flash", ByokFormat.COMPAT_LOW.id)),
    CUSTOM(R.id.providerCustom, null, R.string.byok_other_help, emptyList(), ByokProfile(""));

    // Only the starter form suggests separate effort for longer conversations.
    // Never change an advanced choice, a stored grant or a provider at dispatch.
    fun proposeChat(form: ByokProfile, advanced: Boolean): ByokProfile {
        val explicit = form.forChat()
        if (advanced || chatStarter == null || explicit != initial || form.level != SmartLevel.BALANCED) {
            return explicit
        }
        return explicit.copy(protocol = chatStarter.id)
    }

    companion object {
        fun forEndpoint(url: String?) = entries.firstOrNull { it.endpoint == url } ?: CUSTOM
    }
}
