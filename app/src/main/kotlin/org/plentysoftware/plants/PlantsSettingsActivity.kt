package org.plentysoftware.plants

import android.app.Activity
import android.content.Intent
import android.os.Bundle
import org.fossify.commons.extensions.toast
import org.fossify.commons.helpers.ensureBackgroundThread
import org.plentysoftware.settings.ConnectPage
import org.plentysoftware.settings.PlentySettingsScreen
import org.plentysoftware.settings.SettingsPage
import org.plentysoftware.settings.SettingsRow
import org.plentysoftware.settings.SettingsSection
import org.plentysoftware.settings.SharedPages
import org.plentysoftware.ui.PlentyChoice
import org.plentysoftware.ui.PlentyDialogs
import org.plentysoftware.ui.ask
import org.plentysoftware.ui.choose

/**
 * Plenty Plants' settings: the same layout, names and behaviour as every Plenty app, with Plants and care, and
 * Sources and AI (one page per area, each with its own order and Add a source).
 */
class PlantsSettingsActivity : PlantsBaseActivity() {
    private lateinit var screen: PlentySettingsScreen
    private val prefs by lazy { PlantsPrefs(this) }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        screen = PlentySettingsScreen(this, ::page) { row -> if (SharedPages.changesLook(row, this)) recreate() }
        screen.onCreate()
    }

    override fun onResume() {
        super.onResume()
        screen.onResume()
    }

    private fun s(id: Int) = getString(id)
    private fun redraw() = runOnUiThread { if (!isDestroyed) screen.draw() }

    private fun page(id: String): SettingsPage? = when {
        id == PlentySettingsScreen.MAIN -> main()
        id == CARE -> carePage()
        id == SOURCES -> sourcesPage()
        id == AI -> aiPage()
        id == NOTIFICATIONS -> notificationsPage()
        id.startsWith(AREA) -> areaPage(id.removePrefix(AREA))
        // Sync now runs Plants' registered sync and shows how it went on the page itself (shared code)
        id == ConnectPage.ID -> ConnectPage.page(
            activity = this,
            kinds = listOf(PlantsSync.HOMES to s(R.string.pl_sync_homes), PlantsSync.PLANTS to s(R.string.pl_sync_plants)),
            syncNow = { PlantsSync.maybeSync(this, force = true) { redraw() } },
            redraw = { screen.draw() },
        )
        else -> SharedPages.shared(this, id) { screen.draw() }
    }

    /**
     * The family's main page (the same order in every Plenty app): Plenty Connect, Your data, Backups and Recycle bin,
     * then Plants' own (Homes and spots, Plants and care, Sources and AI), Notifications (care reminders), Permissions,
     * Make it yours, Format (units), Privacy and security, Help, Send feedback and About.
     */
    private fun main(): SettingsPage {
        SharedPages.issuesUrl = "$REPO/issues"
        return SharedPages.main(
            context = this,
            icon = R.drawable.pl_ic_plants,
            description = s(R.string.ps_desc),
            backupRows = org.plentysoftware.share.PlentyBackups.rows(this) { screen.draw() },
            appSections = listOf(
                SettingsSection(
                    // where plants live first, then how they're cared for, then where answers come from
                    s(R.string.ps_section_plants), listOf(
                        SettingsRow.Action(s(R.string.pl_tool_homes), icon = R.drawable.pl_ic_home) { a ->
                            a.startActivity(Intent(a, HomesActivity::class.java))
                        },
                        SettingsRow.Page(s(R.string.ps_care), R.drawable.pl_ic_water, CARE),
                        SettingsRow.Page(s(R.string.ps_sources), R.drawable.pl_ic_sources, SOURCES),
                    )
                ),
            ),
            notificationsPage = NOTIFICATIONS,
            helpUrl = "$REPO#help",
            about = SharedPages.AboutInfo(
                sourceUrl = REPO,
                credits = listOf(
                    "Iris plant identifier by Bruno Paiva (CC BY 4.0)" to "https://huggingface.co/brunopaiva15/iris",
                    "Pl@ntNet (with your own key)" to "https://my.plantnet.org",
                    "Open-Meteo (CC BY 4.0)" to "https://open-meteo.com",
                    "Wikipedia (CC BY-SA 4.0)" to "https://www.wikipedia.org",
                    "GBIF (CC BY 4.0)" to "https://www.gbif.org",
                    "iNaturalist (link)" to "https://www.inaturalist.org",
                    "ASPCA plant list (link)" to "https://www.aspca.org/pet-care/animal-poison-control/toxic-and-non-toxic-plants",
                    "Biosecurity Queensland (link)" to Weeds.moreUrl.ifEmpty { "https://www.business.qld.gov.au" },
                    "TensorFlow Lite (Apache-2.0)" to "https://github.com/tensorflow/tensorflow",
                    "ZXing (Apache-2.0)" to "https://github.com/zxing/zxing",
                ),
            ),
        )
    }

    private fun store() = PlantStore.get(this)

    // -------------------------------------------------------------------------------------------- plants and care

    private fun carePage() = SettingsPage(
        CARE, s(R.string.ps_care), R.drawable.pl_ic_water, s(R.string.ps_care_desc), listOf(
            SettingsSection(
                s(R.string.ps_section_schedule), listOf(
                    SettingsRow.Toggle(s(R.string.ps_seasons), s(R.string.ps_seasons_info), { prefs.seasons }, { prefs.seasons = it }),
                    SettingsRow.Toggle(s(R.string.ps_weather_care), s(R.string.ps_weather_care_info), { prefs.weatherCare }, { prefs.weatherCare = it }),
                    SettingsRow.Choice(s(R.string.ps_rain_skip), s(R.string.ps_rain_skip_info), {
                        listOf(3, 6, 10, 15, 25).map { it to Units.rain(this, it.toDouble()) }
                    }, { prefs.rainSkipMm }, { prefs.rainSkipMm = it }, visible = { prefs.weatherCare }),
                    SettingsRow.Choice(s(R.string.ps_hot_day), s(R.string.ps_hot_day_info), {
                        listOf(30, 32, 33, 35, 38).map { it to getString(R.string.ps_degrees, Units.deg(this, it.toDouble())) }
                    }, { prefs.hotDay }, { prefs.hotDay = it }, visible = { prefs.weatherCare }),
                )
            ),
            SettingsSection(
                s(R.string.pl_who_lives_here), listOf(
                    SettingsRow.Toggle(s(R.string.pl_dogs), null, { "dog" in prefs.household }, { prefs.household = if (it) prefs.household + "dog" else prefs.household - "dog" }),
                    SettingsRow.Toggle(s(R.string.pl_cats), null, { "cat" in prefs.household }, { prefs.household = if (it) prefs.household + "cat" else prefs.household - "cat" }),
                    SettingsRow.Toggle(s(R.string.pl_kids), null, { "kids" in prefs.household }, { prefs.household = if (it) prefs.household + "kids" else prefs.household - "kids" }),
                    SettingsRow.Note(s(R.string.ps_household_note)),
                )
            ),
            SettingsSection(
                s(R.string.ps_section_family), listOf(
                    SettingsRow.Choice(s(R.string.ps_who_sees), s(R.string.ps_who_sees_info), {
                        listOf("household" to s(R.string.ps_who_household), "private" to s(R.string.ps_who_private))
                    }, { prefs.whoSees }, { prefs.whoSees = it }),
                    SettingsRow.Action(s(R.string.ps_my_name), s(R.string.ps_my_name_info), value = { PlantsSync.myName(this).ifEmpty { s(R.string.ps_not_set) } }) { a ->
                        Bits.inputType(PlentyDialogs.ask(a, s(R.string.ps_my_name), s(R.string.ps_my_name_hint), prefs.myName) { n -> prefs.myName = n.take(60); screen.draw() },
                            android.text.InputType.TYPE_CLASS_TEXT or android.text.InputType.TYPE_TEXT_VARIATION_PERSON_NAME or android.text.InputType.TYPE_TEXT_FLAG_CAP_WORDS)
                    },
                )
            ),
            SettingsSection(
                s(R.string.ps_section_screens), listOf(
                    SettingsRow.Choice(s(R.string.ps_sort), null, {
                        listOf("care" to s(R.string.pl_sort_care), "name" to s(R.string.pl_sort_name), "recent" to s(R.string.pl_sort_recent))
                    }, { prefs.sort }, { prefs.sort = it }),
                )
            ),
        )
    )

    // -------------------------------------------------------------------------------------------- reminders

    private fun timeName(min: Int): String {
        val cal = java.util.Calendar.getInstance().apply { set(java.util.Calendar.HOUR_OF_DAY, min / 60); set(java.util.Calendar.MINUTE, min % 60) }
        // 12- or 24-hour as Settings › Format says
        return Units.time(this, cal.timeInMillis)
    }

    /** Notifications: the care reminder (and away mode), then Android's notification settings for Plants. */
    private fun notificationsPage(): SettingsPage = SharedPages.notifications(
        this, NOTIFICATIONS, s(R.string.ps_reminders_desc), listOf(
            SettingsSection(
                s(R.string.ps_reminders), listOf(
                    SettingsRow.Toggle(s(R.string.ps_daily_reminder), s(R.string.ps_daily_reminder_info), { prefs.remind }, {
                        prefs.remind = it
                        Reminders.schedule(this)
                        if (it) askNotifications()
                    }),
                    SettingsRow.Choice(s(R.string.ps_remind_at), null, {
                        listOf(6 * 60, 7 * 60, 8 * 60, 9 * 60, 12 * 60, 17 * 60, 18 * 60, 19 * 60).map { it to timeName(it) }
                    }, { prefs.remindAt }, { prefs.remindAt = it; Reminders.schedule(this) }, visible = { prefs.remind }),
                    SettingsRow.Action(s(R.string.pl_tool_away), s(R.string.pl_away_info), value = {
                        if (prefs.awayUntil > System.currentTimeMillis()) Units.date(this, prefs.awayUntil) else s(R.string.ps_off)
                    }) { a -> ToolActivity.open(a, ToolActivity.AWAY) },
                    // says what happened: shown, nothing due today, or why not (on the row and as a message)
                    SettingsRow.Action(s(R.string.ps_try_reminder), s(R.string.ps_try_reminder_info)) { _ ->
                        askNotifications()
                        ensureBackgroundThread {
                            val words = s(when (Reminders.show(this)) {
                                Reminders.Shown.SHOWN -> R.string.ps_try_reminder_shown
                                Reminders.Shown.NOTHING_DUE -> R.string.ps_try_reminder_nothing
                                Reminders.Shown.OFF -> R.string.ps_try_reminder_off
                                Reminders.Shown.NOT_ALLOWED -> R.string.ps_try_reminder_not_allowed
                            })
                            runOnUiThread { if (!isDestroyed) PlentyDialogs.show(this, s(R.string.ps_try_reminder), words, s(org.fossify.commons.R.string.ok), {}) }
                        }
                    },
                )
            ),
        )
    )

    private fun askNotifications() {
        if (android.os.Build.VERSION.SDK_INT >= 33 && checkSelfPermission(android.Manifest.permission.POST_NOTIFICATIONS) != android.content.pm.PackageManager.PERMISSION_GRANTED) {
            requestPermissions(arrayOf(android.Manifest.permission.POST_NOTIFICATIONS), 41)
        }
    }

    // -------------------------------------------------------------------------------------------- sources and AI

    private fun areaName(area: String) = s(when (area) {
        Sources.IDENTIFY -> R.string.ps_area_identify
        Sources.DIAGNOSE -> R.string.ps_area_diagnose
        Sources.INFO -> R.string.ps_area_info
        Sources.SAFETY -> R.string.ps_area_safety
        else -> R.string.ps_area_weather
    })

    private fun areaIcon(area: String) = when (area) {
        Sources.IDENTIFY -> R.drawable.pl_ic_identify
        Sources.DIAGNOSE -> R.drawable.pl_ic_diagnose
        Sources.INFO -> R.drawable.pl_ic_note
        Sources.SAFETY -> R.drawable.pl_ic_shield
        else -> R.drawable.pl_ic_weather
    }

    private fun sourcesPage() = SettingsPage(
        SOURCES, s(R.string.ps_sources), R.drawable.pl_ic_sources, s(R.string.ps_sources_desc), listOf(
            SettingsSection(
                s(R.string.ps_section_areas), Sources.AREAS.map { area ->
                    SettingsRow.Page(areaName(area), areaIcon(area), AREA + area, summary = {
                        val on = Sources.active(this, area).size
                        resources.getQuantityString(R.plurals.ps_sources_on, on, on)
                    })
                }
            ),
            SettingsSection(
                s(R.string.ps_section_ai), listOf(
                    SettingsRow.Page(s(R.string.ps_ai), R.drawable.pl_ic_ai, AI, summary = { aiSummary() }),
                )
            ),
            SettingsSection(null, listOf(SettingsRow.Note(s(R.string.ps_sources_privacy)))),
        )
    )

    private fun areaPage(area: String): SettingsPage {
        val list = Sources.inArea(this, area)
        val rows = ArrayList<SettingsRow>()
        for (src in list) {
            // the settings screen shows no words under a switch: what it needs goes in its ⓘ
            val info = listOfNotNull(src.about, sourceSummary(src)?.takeIf { src.builtIn }, s(if (src.builtIn) R.string.ps_built_in else R.string.ps_added_by_you)).joinToString("\n\n")
            rows.add(SettingsRow.Toggle(src.name, info, { Sources.isOn(this, src.id) }, { Sources.setOn(this, src.id, it) }))
        }
        val custom = list.filter { !it.builtIn }
        return SettingsPage(
            AREA + area, areaName(area), areaIcon(area), s(when (area) {
                Sources.IDENTIFY -> R.string.ps_area_identify_desc
                Sources.DIAGNOSE -> R.string.ps_area_diagnose_desc
                Sources.INFO -> R.string.ps_area_info_desc
                Sources.SAFETY -> R.string.ps_area_safety_desc
                else -> R.string.ps_area_weather_desc
            }), listOfNotNull(
                SettingsSection(s(R.string.ps_section_in_order), rows),
                SettingsSection(
                    null, listOfNotNull(
                        SettingsRow.Action(s(R.string.ps_add_source), s(R.string.ps_add_source_info), icon = org.fossify.commons.R.drawable.ic_plus_vector) { a -> addSource(a, area) },
                        SettingsRow.Action(s(R.string.ps_change_order), s(R.string.ps_change_order_info)) { a -> reorder(a, area) }.takeIf { list.size > 1 },
                        SettingsRow.Action(s(R.string.pl_plantnet_key), s(R.string.pl_plantnet_key_how), value = {
                            s(if (Sources.plantNetKey(this).isEmpty()) R.string.ps_not_set else R.string.ps_set)
                        }) { a -> SourcesUi.plantNetKey(a) { redraw() } }.takeIf { area == Sources.IDENTIFY || area == Sources.DIAGNOSE },
                    )
                ),
                if (custom.isEmpty()) null else SettingsSection(
                    s(R.string.ps_section_yours), custom.map { src ->
                        SettingsRow.Action(src.name, null, value = { kindName(src.kind) }) { a -> editSource(a, src) }
                    }
                ),
            )
        )
    }

    private fun sourceSummary(src: Sources.Source): String? = when {
        src.id == Sources.ID_PLANTNET || src.id == Sources.DX_PLANTNET -> if (Sources.plantNetKey(this).isEmpty()) s(R.string.ps_needs_key) else null
        src.id == Sources.ID_PHONE -> if (!OnPhone.available(this)) s(R.string.ps_model_missing) else null
        src.id == Sources.ID_SERVER -> if (!org.plentysoftware.connect.Connect.client(this).isJoined) s(R.string.ps_needs_connect) else null
        !src.builtIn -> kindName(src.kind)
        else -> null
    }

    private fun kindName(kind: String) = s(when (kind) {
        Sources.KIND_PLANTNET -> R.string.ps_kind_plantnet
        Sources.KIND_PLANTID -> R.string.ps_kind_plantid
        Sources.KIND_OPENMETEO -> R.string.ps_kind_openmeteo
        else -> R.string.ps_kind_link
    })

    /** What can be added to each area. */
    private fun kindsFor(area: String) = when (area) {
        Sources.IDENTIFY, Sources.DIAGNOSE -> listOf(Sources.KIND_PLANTNET, Sources.KIND_PLANTID, Sources.KIND_LINK)
        Sources.WEATHER -> listOf(Sources.KIND_OPENMETEO)
        else -> listOf(Sources.KIND_LINK)
    }

    private fun kindInfo(kind: String) = s(when (kind) {
        Sources.KIND_PLANTNET -> R.string.ps_kind_plantnet_info
        Sources.KIND_PLANTID -> R.string.ps_kind_plantid_info
        Sources.KIND_OPENMETEO -> R.string.ps_kind_openmeteo_info
        else -> R.string.ps_kind_link_info
    })

    private fun addSource(a: Activity, area: String) {
        val kinds = kindsFor(area)
        if (kinds.size == 1) {
            askSource(a, area, kinds.first(), null)
            return
        }
        PlentyDialogs.choose(a, s(R.string.ps_add_source), areaName(area), kinds.map { k -> PlentyChoice(kindName(k), kindInfo(k)) { askSource(a, area, k, null) } })
    }

    /** Name, address and key, one at a time. [old] is the source being changed (null for a new one). */
    private fun askSource(a: Activity, area: String, kind: String, old: Sources.Source?) {
        val urlHint = s(when (kind) {
            Sources.KIND_LINK -> R.string.ps_link_hint
            Sources.KIND_OPENMETEO -> R.string.ps_openmeteo_hint
            else -> R.string.ps_server_hint
        })
        val defaultName = when (kind) {
            Sources.KIND_PLANTNET -> "Pl@ntNet"
            Sources.KIND_PLANTID -> "Plant.id"
            else -> ""
        }
        PlentyDialogs.ask(a, s(R.string.ps_source_name), s(R.string.ps_source_name_hint), old?.name ?: defaultName) { name ->
            val needsUrl = kind == Sources.KIND_LINK || kind == Sources.KIND_OPENMETEO
            val needsKey = kind == Sources.KIND_PLANTID || kind == Sources.KIND_PLANTNET
            val afterUrl = { url: String ->
                if (needsKey) PlentyDialogs.ask(a, s(R.string.ps_source_key), s(R.string.pl_api_key_hint), old?.key.orEmpty(), password = true, note = s(R.string.pl_key_stays)) { key ->
                    save(area, kind, name, url, key, old)
                } else save(area, kind, name, url, "", old)
            }
            when {
                kind == Sources.KIND_PLANTID -> afterUrl("")
                needsUrl -> Bits.asAddress(PlentyDialogs.ask(a, s(R.string.ps_source_address), urlHint, old?.url.orEmpty(), note = if (kind == Sources.KIND_LINK) s(R.string.ps_link_note) else null) { url ->
                    if (!okAddress(url)) toast(R.string.ps_bad_address) else afterUrl(url)
                })
                // Pl@ntNet: a server of your own that answers like it, or blank for Pl@ntNet itself
                else -> PlentyDialogs.choose(a, s(R.string.ps_source_address), s(R.string.ps_plantnet_where), listOf(
                    PlentyChoice("my-api.plantnet.org") { afterUrl("") },
                    PlentyChoice(s(R.string.ps_own_server)) {
                        Bits.asAddress(PlentyDialogs.ask(a, s(R.string.ps_source_address), urlHint, old?.url.orEmpty()) { url ->
                            if (!okAddress(url)) toast(R.string.ps_bad_address) else afterUrl(url)
                        })
                    },
                ))
            }
        }
    }

    /** https, or plain http only to an address on your own network (a home server): never plain http on the internet. */
    private fun okAddress(url: String) = org.plentysoftware.PlentyNet.safeToUse(url)

    private fun save(area: String, kind: String, name: String, url: String, key: String, old: Sources.Source?) {
        val about = getString(R.string.ps_custom_about, kindName(kind))
        Sources.addCustom(this, Sources.Source(old?.id.orEmpty(), area, name, about, false, kind, url, key))
        toast(getString(R.string.ps_source_added, name))
        redraw()
    }

    private fun editSource(a: Activity, src: Sources.Source) {
        PlentyDialogs.choose(a, src.name, kindName(src.kind) + if (src.url.isNotEmpty()) "\n" + src.url else "", listOf(
            PlentyChoice(s(R.string.ps_change_source)) { askSource(a, src.area, src.kind, src) },
            PlentyChoice(s(R.string.ps_remove_source), danger = true) {
                PlentyDialogs.show(a, s(R.string.ps_remove_source), getString(R.string.ps_remove_source_q, src.name), s(R.string.pl_delete), {
                    Sources.removeCustom(this, src.id)
                    redraw()
                }, s(org.fossify.commons.R.string.cancel))
            },
        ))
    }

    private fun reorder(a: Activity, area: String) {
        val list = Sources.inArea(this, area)
        PlentyDialogs.choose(a, s(R.string.ps_change_order), s(R.string.ps_which_to_move), list.mapIndexed { i, src ->
            PlentyChoice("${i + 1}.  ${src.name}") {
                PlentyDialogs.choose(a, src.name, null, listOfNotNull(
                    PlentyChoice(s(R.string.ps_move_first)) { Sources.move(this, area, src.id, -list.size); redraw() }.takeIf { i > 0 },
                    PlentyChoice(s(R.string.ps_move_up)) { Sources.move(this, area, src.id, -1); redraw() }.takeIf { i > 0 },
                    PlentyChoice(s(R.string.ps_move_down)) { Sources.move(this, area, src.id, 1); redraw() }.takeIf { i < list.size - 1 },
                    PlentyChoice(s(R.string.ps_move_last)) { Sources.move(this, area, src.id, list.size); redraw() }.takeIf { i < list.size - 1 },
                ))
            }
        })
    }

    private fun aiSummary(): String = when {
        !Sources.Ai.on(this) -> s(R.string.ps_off)
        !Sources.Ai.ready(this) -> s(R.string.ps_ai_not_ready)
        else -> aiKindName(Sources.Ai.kind(this))
    }

    private fun aiKindName(k: String) = s(when (k) {
        Sources.Ai.ANTHROPIC -> R.string.ps_ai_anthropic
        Sources.Ai.SERVER -> R.string.ps_ai_server
        else -> R.string.ps_ai_openai
    })

    private fun aiPage(): SettingsPage {
        val kind = Sources.Ai.kind(this)
        val set = kind.isNotEmpty()
        return SettingsPage(
            AI, s(R.string.ps_ai), R.drawable.pl_ic_ai, s(R.string.ps_ai_desc), listOf(
                SettingsSection(
                    null, listOf(
                        SettingsRow.Toggle(s(R.string.ps_ai_on), s(R.string.ps_ai_on_info), { Sources.Ai.on(this) }, { on ->
                            Sources.Ai.setOn(this, on)
                            if (on && !set) runOnUiThread { pickAi(this) }
                        }, summary = { if (Sources.Ai.on(this) && !Sources.Ai.ready(this)) s(R.string.ps_ai_not_ready) else null }),
                    )
                ),
                SettingsSection(
                    s(R.string.ps_section_ai_setup), listOfNotNull(
                        SettingsRow.Action(s(R.string.ps_ai_kind), null, value = { if (set) aiKindName(kind) else s(R.string.ps_not_set) }) { a -> pickAi(a) },
                        SettingsRow.Action(s(R.string.ps_ai_address), s(R.string.ps_ai_address_info), value = { Sources.Ai.url(this).ifEmpty { s(R.string.ps_default_address) } }) { a ->
                            Bits.asAddress(PlentyDialogs.ask(a, s(R.string.ps_ai_address), s(R.string.ps_ai_address_hint), Sources.Ai.url(this)) { u ->
                                if (!okAddress(u)) toast(R.string.ps_bad_address)
                                else { Sources.Ai.set(this, kind, u, Sources.Ai.key(this), Sources.Ai.model(this)); redraw() }
                            })
                        }.takeIf { set && kind != Sources.Ai.SERVER },
                        SettingsRow.Action(s(R.string.ps_source_key), null, value = { s(if (Sources.Ai.key(this).isEmpty()) R.string.ps_not_set else R.string.ps_set) }) { a ->
                            PlentyDialogs.ask(a, s(R.string.ps_source_key), s(R.string.pl_api_key_hint), Sources.Ai.key(this), password = true, note = s(R.string.pl_key_stays)) { k ->
                                Sources.Ai.set(this, kind, Sources.Ai.url(this), k, Sources.Ai.model(this)); redraw()
                            }
                        }.takeIf { set && kind != Sources.Ai.SERVER },
                        SettingsRow.Action(s(R.string.ps_ai_model), s(R.string.ps_ai_model_info), value = { Sources.Ai.model(this).ifEmpty { s(R.string.ps_not_set) } }) { a ->
                            Bits.inputType(PlentyDialogs.ask(a, s(R.string.ps_ai_model), s(R.string.ps_ai_model_hint), Sources.Ai.model(this)) { m ->
                                Sources.Ai.set(this, kind, Sources.Ai.url(this), Sources.Ai.key(this), m); redraw()
                            }, android.text.InputType.TYPE_CLASS_TEXT or android.text.InputType.TYPE_TEXT_FLAG_NO_SUGGESTIONS)
                        }.takeIf { set && kind != Sources.Ai.SERVER },
                        SettingsRow.Action(s(R.string.ps_ai_test), s(R.string.ps_ai_test_info)) { _ ->
                            toast(R.string.ps_ai_testing)
                            ensureBackgroundThread {
                                val problem = Ai.test(this)
                                runOnUiThread { toast(problem ?: s(R.string.ps_ai_works)) }
                            }
                        }.takeIf { set },
                        SettingsRow.Action(s(R.string.ps_ai_forget), s(R.string.ps_ai_forget_info), danger = true) { _ -> Sources.Ai.forget(this); redraw() }.takeIf { set },
                    )
                ),
                SettingsSection(null, listOf(SettingsRow.Note(s(R.string.ps_ai_privacy)))),
            )
        )
    }

    private fun pickAi(a: Activity) {
        PlentyDialogs.choose(a, s(R.string.ps_ai_kind), s(R.string.ps_ai_kind_info), listOf(
            PlentyChoice(s(R.string.ps_ai_openai), s(R.string.ps_ai_openai_info)) {
                Sources.Ai.set(this, Sources.Ai.OPENAI, Sources.Ai.url(this), Sources.Ai.key(this), Sources.Ai.model(this).ifEmpty { "gpt-4o-mini" }); redraw()
            },
            PlentyChoice(s(R.string.ps_ai_anthropic), s(R.string.ps_ai_anthropic_info)) {
                Sources.Ai.set(this, Sources.Ai.ANTHROPIC, "", Sources.Ai.key(this), "claude-haiku-5-5"); redraw()
            },
            PlentyChoice(s(R.string.ps_ai_local), s(R.string.ps_ai_local_info)) {
                Sources.Ai.set(this, Sources.Ai.OPENAI, "http://192.168.1.10:11434/v1", "", Sources.Ai.model(this).ifEmpty { "llama3.2-vision" }); redraw()
            },
            PlentyChoice(s(R.string.ps_ai_server), s(R.string.ps_ai_server_info)) {
                Sources.Ai.set(this, Sources.Ai.SERVER, "", "", ""); redraw()
            },
        ))
    }

    companion object {
        const val CARE = "care"
        const val SOURCES = "sources"
        const val AREA = "area_"
        const val AI = "ai"
        const val NOTIFICATIONS = "plants_notifications"
        const val REPO = "https://github.com/plentysoftware/plenty-plants"
    }
}
