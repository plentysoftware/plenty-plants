package org.plentysoftware.plants

import android.content.Context
import org.json.JSONArray
import org.json.JSONObject

/**
 * Diagnose: the symptom checker on this phone weighs what you noticed against the plant's care, its spot, its
 * watering log and the home's weather, and ranks the likely causes: Likely, Possible, Normal and Rule out, so a guess
 * never reads as a certainty. Online disease checks (Pl@ntNet, Plant.id) add what they see in the close-ups.
 */
object Diagnose {
    enum class Verdict { LIKELY, POSSIBLE, NORMAL, RULE_OUT }

    class Cause(
        val id: String,
        val title: String,
        val verdict: Verdict,
        val why: String,
        val steps: List<String>,
        val ifNeeded: String = "",
        val source: String = "",
        val serious: Boolean = false,
    ) {
        fun toJson(): JSONObject = JSONObject().put("id", id).put("title", title).put("verdict", verdict.name).put("why", why)
            .put("steps", JSONArray(steps)).put("ifNeeded", ifNeeded).put("source", source).put("serious", serious)

        companion object {
            fun fromJson(o: JSONObject) = Cause(o.optString("id"), o.optString("title"),
                try { Verdict.valueOf(o.optString("verdict")) } catch (_: Exception) { Verdict.POSSIBLE },
                o.optString("why"), o.optJSONArray("steps")?.let { a -> (0 until a.length()).map { a.optString(it) } } ?: emptyList(),
                o.optString("ifNeeded"), o.optString("source"), o.optBoolean("serious"))
        }
    }

    /** What you told it (most filled in from the plant's history). */
    class Answers(
        val symptoms: Set<String>,
        val changes: Set<String>,
        /** Light where it lives (Light key). */
        val light: String,
        /** How often you water, in days (0: don't know). */
        val waterDays: Int,
        val outdoors: Boolean,
        /** "yes", "no" or "" (don't know). */
        val drains: String,
        val note: String = "",
    )

    class Report(val status: Int, val headline: String, val causes: List<Cause>, val sources: List<String>, val problems: List<String>) {
        fun toJson(): JSONObject = JSONObject().put("status", status).put("headline", headline)
            .put("causes", JSONArray(causes.map { it.toJson() })).put("sources", JSONArray(sources)).put("problems", JSONArray(problems))

        companion object {
            const val HEALTHY = 0
            const val WATCH = 1
            const val STRESSED = 2
            const val ATTENTION = 3

            fun fromJson(o: JSONObject) = Report(o.optInt("status"), o.optString("headline"),
                o.optJSONArray("causes")?.let { a -> (0 until a.length()).mapNotNull { a.optJSONObject(it)?.let(Cause::fromJson) } } ?: emptyList(),
                o.optJSONArray("sources")?.let { a -> (0 until a.length()).map { a.optString(it) } } ?: emptyList(),
                o.optJSONArray("problems")?.let { a -> (0 until a.length()).map { a.optString(it) } } ?: emptyList())
        }
    }

    /** The symptoms you can pick, as (id, words). */
    fun symptoms(c: Context): List<Pair<String, String>> = listOf(
        "droop" to R.string.pl_sym_droop, "curl" to R.string.pl_sym_curl, "yellow" to R.string.pl_sym_yellow,
        "yellow_lower" to R.string.pl_sym_yellow_lower, "brown_tips" to R.string.pl_sym_brown_tips, "brown_spots" to R.string.pl_sym_brown_spots,
        "black_spots" to R.string.pl_sym_black_spots, "crispy" to R.string.pl_sym_crispy, "pale" to R.string.pl_sym_pale,
        "leaf_drop" to R.string.pl_sym_leaf_drop, "mushy" to R.string.pl_sym_mushy, "smell" to R.string.pl_sym_smell,
        "leggy" to R.string.pl_sym_leggy, "slow" to R.string.pl_sym_slow, "bumps" to R.string.pl_sym_bumps,
        "sticky" to R.string.pl_sym_sticky, "white_fluff" to R.string.pl_sym_white_fluff, "webbing" to R.string.pl_sym_webbing,
        "bugs" to R.string.pl_sym_bugs, "gnats" to R.string.pl_sym_gnats, "holes" to R.string.pl_sym_holes,
        "white_powder" to R.string.pl_sym_white_powder, "roots_out" to R.string.pl_sym_roots_out,
    ).map { it.first to c.getString(it.second) }

    fun changes(c: Context): List<Pair<String, String>> = listOf(
        "moved" to R.string.pl_chg_moved, "repotted" to R.string.pl_chg_repotted, "fertilised" to R.string.pl_chg_fertilised,
        "new_home" to R.string.pl_chg_new_home, "holiday" to R.string.pl_chg_holiday, "cold_snap" to R.string.pl_chg_cold,
    ).map { it.first to c.getString(it.second) }

    /** The symptom checker: ranked causes from the answers, the plant and the weather. */
    fun check(c: Context, plant: Plant?, a: Answers, weather: Weather.Report?): List<Cause> {
        val s = a.symptoms
        val e = Library.get(c, plant?.careKey) ?: plant?.let { Library.find(c, it.scientific, it.name) }
        val need = Light.of(plant?.lightNeed?.ifEmpty { null } ?: e?.light) ?: Light.MEDIUM
        val here = Light.of(a.light)
        val recommended = plant?.every(Task.WATER)?.takeIf { it > 0 } ?: e?.waterWarm ?: 0
        val waterMore = recommended > 0 && a.waterDays > 0 && a.waterDays * 10 < recommended * 7 // much more often than it wants
        val waterLess = recommended > 0 && a.waterDays > 0 && a.waterDays * 10 > recommended * 15
        val hot = (weather?.recentMax ?: 0.0) >= 33
        val cold = (weather?.days?.minOfOrNull { it.min } ?: 20.0) < 10 || "cold_snap" in a.changes
        val lastFeed = plant?.last(Task.FERTILISE) ?: 0L
        val noFeed = plant != null && (lastFeed == 0L || System.currentTimeMillis() - lastFeed > 90 * 86_400_000L)
        val name = plant?.name ?: c.getString(R.string.pl_this_plant)

        val out = ArrayList<Cause>()
        fun score(vararg parts: Pair<Boolean, Int>) = parts.filter { it.first }.sumOf { it.second }
        fun verdict(n: Int) = when {
            n >= 5 -> Verdict.LIKELY
            n >= 3 -> Verdict.POSSIBLE
            else -> null
        }
        fun why(vararg reasons: Pair<Boolean, String>) = reasons.filter { it.first }.joinToString(" ") { it.second }

        // too much water, root rot
        run {
            val n = score(("mushy" in s) to 3, ("smell" in s) to 3, ("yellow" in s) to 2, ("droop" in s) to 1, ("black_spots" in s) to 1,
                ("gnats" in s) to 1, waterMore to 2, (a.drains == "no") to 2)
            val serious = "mushy" in s || "smell" in s
            verdict(n)?.let {
                out.add(Cause("overwater", c.getString(R.string.pl_cause_overwater), it,
                    why(waterMore to c.getString(R.string.pl_why_water_often, a.waterDays, recommended), ("mushy" in s || "smell" in s) to c.getString(R.string.pl_why_rot),
                        (a.drains == "no") to c.getString(R.string.pl_why_no_drain), ("yellow" in s && !waterMore) to c.getString(R.string.pl_why_yellow_wet)).ifEmpty { c.getString(R.string.pl_why_overwater) },
                    listOf(c.getString(R.string.pl_fix_dry_out), c.getString(R.string.pl_fix_check_roots), c.getString(R.string.pl_fix_drainage)),
                    c.getString(R.string.pl_fix_overwater_if), serious = serious))
            }
            if (it_ruleOut(waterLess && "mushy" !in s && "droop" in s)) out.add(Cause("overwater-no", c.getString(R.string.pl_cause_overwater), Verdict.RULE_OUT,
                c.getString(R.string.pl_why_not_overwater, a.waterDays), emptyList()))
        }
        // too little water
        run {
            val n = score(("droop" in s) to 2, ("crispy" in s) to 2, ("curl" in s) to 1, ("brown_tips" in s) to 1, ("leaf_drop" in s) to 1,
                waterLess to 2, (hot && a.outdoors) to 1, ("holiday" in a.changes) to 2)
            verdict(n)?.let {
                out.add(Cause("underwater", c.getString(R.string.pl_cause_underwater), it,
                    why(waterLess to c.getString(R.string.pl_why_water_rarely, a.waterDays, recommended), ("holiday" in a.changes) to c.getString(R.string.pl_why_holiday),
                        (hot && a.outdoors) to c.getString(R.string.pl_why_hot_dries, Units.deg(c, weather?.recentMax ?: 0.0))).ifEmpty { c.getString(R.string.pl_why_underwater) },
                    listOf(c.getString(R.string.pl_fix_soak), c.getString(R.string.pl_fix_water_morning), c.getString(R.string.pl_fix_mulch))))
            }
        }
        // heat and sun
        run {
            val tooBright = here != null && here.ordinal > need.ordinal
            val n = score(("curl" in s) to 2, ("crispy" in s) to 1, ("droop" in s) to 1, ("pale" in s) to 1, hot to 2, (a.outdoors && tooBright) to 2, (tooBright && !a.outdoors) to 1)
            verdict(n)?.let {
                out.add(Cause("heat", c.getString(R.string.pl_cause_heat), it,
                    why(hot to c.getString(R.string.pl_why_hot, Units.deg(c, weather?.recentMax ?: 0.0)), tooBright to c.getString(R.string.pl_why_too_bright),
                        ("curl" in s) to c.getString(R.string.pl_why_curl)).ifEmpty { c.getString(R.string.pl_why_heat) },
                    listOf(c.getString(R.string.pl_fix_shade), c.getString(R.string.pl_fix_water_morning), c.getString(R.string.pl_fix_no_feed_heat))))
            }
        }
        // not enough light
        run {
            val tooDark = here != null && here.ordinal < need.ordinal
            val n = score(("leggy" in s) to 3, ("pale" in s) to 1, ("slow" in s) to 1, ("leaf_drop" in s) to 1, tooDark to 2)
            verdict(n)?.let {
                out.add(Cause("lowlight", c.getString(R.string.pl_cause_lowlight), it,
                    why(tooDark to c.getString(R.string.pl_why_too_dark), ("leggy" in s) to c.getString(R.string.pl_why_leggy)).ifEmpty { c.getString(R.string.pl_why_lowlight) },
                    listOf(c.getString(R.string.pl_fix_brighter), c.getString(R.string.pl_fix_light_meter), c.getString(R.string.pl_fix_prune_leggy))))
            }
        }
        // cold
        run {
            val n = score(cold to 3, ("black_spots" in s) to 1, ("droop" in s) to 1, ("leaf_drop" in s) to 1, ("mushy" in s) to 1)
            verdict(n)?.let {
                out.add(Cause("cold", c.getString(R.string.pl_cause_cold), it, c.getString(R.string.pl_why_cold, Units.deg(c, 10.0)),
                    listOf(c.getString(R.string.pl_fix_warm), c.getString(R.string.pl_fix_less_water_cold), c.getString(R.string.pl_fix_wait_cut))))
            }
        }
        // dry air
        run {
            val misty = (e?.mist ?: 0) > 0
            val n = score(("brown_tips" in s) to 2, ("crispy" in s) to 1, misty to 1, (!a.outdoors && "curl" in s) to 1)
            verdict(n)?.let {
                out.add(Cause("dryair", c.getString(R.string.pl_cause_dryair), it,
                    if (misty) c.getString(R.string.pl_why_dryair_kind, e?.name ?: name) else c.getString(R.string.pl_why_dryair),
                    listOf(c.getString(R.string.pl_fix_group), c.getString(R.string.pl_fix_pebble_tray), c.getString(R.string.pl_fix_soft_water))))
            }
        }
        // hungry
        run {
            val n = score(("pale" in s) to 2, ("yellow" in s) to 1, ("slow" in s) to 1, noFeed to 1, ("yellow_lower" in s) to 1)
            verdict(n)?.let {
                out.add(Cause("hungry", c.getString(R.string.pl_cause_hungry), it,
                    if (noFeed) c.getString(R.string.pl_why_no_feed) else c.getString(R.string.pl_why_hungry),
                    listOf(c.getString(R.string.pl_fix_feed_half), c.getString(R.string.pl_fix_worm_tea), c.getString(R.string.pl_fix_fresh_mix))))
            }
        }
        // too much fertiliser
        run {
            val n = score(("fertilised" in a.changes) to 3, ("brown_tips" in s) to 1, ("crispy" in s) to 1, ("droop" in s) to 1)
            verdict(n)?.let {
                out.add(Cause("burn", c.getString(R.string.pl_cause_burn), it, c.getString(R.string.pl_why_burn),
                    listOf(c.getString(R.string.pl_fix_flush), c.getString(R.string.pl_fix_pause_feed))))
            }
        }
        // moved, repotted
        run {
            val moved = "moved" in a.changes || "repotted" in a.changes || "new_home" in a.changes
            val n = score(moved to 3, ("leaf_drop" in s) to 2, ("droop" in s) to 1, ("yellow" in s) to 1)
            verdict(n)?.let {
                out.add(Cause("shock", c.getString(R.string.pl_cause_shock), it, c.getString(R.string.pl_why_shock),
                    listOf(c.getString(R.string.pl_fix_leave_be), c.getString(R.string.pl_fix_no_feed_month))))
            }
        }
        // sap suckers: mealybug, scale, aphids
        run {
            val n = score(("sticky" in s) to 3, ("white_fluff" in s) to 3, ("bugs" in s) to 2, ("bumps" in s) to 1, ("curl" in s) to 1)
            verdict(n)?.let {
                out.add(Cause("sapsuckers", c.getString(R.string.pl_cause_sapsuckers), it,
                    why(("white_fluff" in s) to c.getString(R.string.pl_why_fluff), ("sticky" in s) to c.getString(R.string.pl_why_sticky)).ifEmpty { c.getString(R.string.pl_why_bugs) },
                    listOf(c.getString(R.string.pl_fix_isolate), c.getString(R.string.pl_fix_metho), c.getString(R.string.pl_fix_soap_spray)),
                    c.getString(R.string.pl_fix_neem_if), serious = true))
            }
        }
        // spider mites
        run {
            val n = score(("webbing" in s) to 4, ("pale" in s) to 1, ("crispy" in s) to 1, (hot && !a.outdoors) to 1)
            verdict(n)?.let {
                out.add(Cause("mites", c.getString(R.string.pl_cause_mites), it, c.getString(R.string.pl_why_mites),
                    listOf(c.getString(R.string.pl_fix_isolate), c.getString(R.string.pl_fix_shower), c.getString(R.string.pl_fix_humidity_mites)),
                    c.getString(R.string.pl_fix_neem_if), serious = true))
            }
        }
        // fungus gnats
        run {
            val n = score(("gnats" in s) to 4, waterMore to 1)
            verdict(n)?.let {
                out.add(Cause("gnats", c.getString(R.string.pl_cause_gnats), it, c.getString(R.string.pl_why_gnats),
                    listOf(c.getString(if (org.plentysoftware.theme.PlentyRegion.metric(c)) R.string.pl_fix_dry_top else R.string.pl_fix_dry_top_in), c.getString(R.string.pl_fix_sticky_traps), c.getString(R.string.pl_fix_bottom_water))))
            }
        }
        // leaf spots
        run {
            val wet = (weather?.days?.sumOf { it.rain } ?: 0.0) > 20
            val n = score(("brown_spots" in s) to 3, ("black_spots" in s) to 2, (wet && a.outdoors) to 1, ("yellow" in s) to 1)
            verdict(n)?.let {
                out.add(Cause("leafspot", c.getString(R.string.pl_cause_leafspot), it,
                    if (wet && a.outdoors) c.getString(R.string.pl_why_leafspot_wet) else c.getString(R.string.pl_why_leafspot),
                    listOf(c.getString(R.string.pl_fix_remove_leaves), c.getString(R.string.pl_fix_water_soil), c.getString(R.string.pl_fix_airflow)),
                    c.getString(R.string.pl_fix_copper_if)))
            }
        }
        // powdery mildew
        if ("white_powder" in s) out.add(Cause("mildew", c.getString(R.string.pl_cause_mildew), Verdict.LIKELY, c.getString(R.string.pl_why_mildew),
            listOf(c.getString(R.string.pl_fix_remove_leaves), c.getString(R.string.pl_fix_milk_spray), c.getString(R.string.pl_fix_airflow))))
        // chewing pests
        if ("holes" in s) out.add(Cause("chewers", c.getString(R.string.pl_cause_chewers), if ("bugs" in s) Verdict.LIKELY else Verdict.POSSIBLE,
            c.getString(R.string.pl_why_chewers), listOf(c.getString(R.string.pl_fix_night_check), c.getString(R.string.pl_fix_pick_off)), c.getString(R.string.pl_fix_btk_if)))
        // root bound
        run {
            val n = score(("roots_out" in s) to 3, ("slow" in s) to 1, ("droop" in s) to 1, waterMore.not() to 0)
            verdict(n)?.let {
                out.add(Cause("rootbound", c.getString(R.string.pl_cause_rootbound), it, c.getString(R.string.pl_why_rootbound),
                    listOf(c.getString(R.string.pl_fix_repot_up), c.getString(R.string.pl_fix_tease_roots))))
            }
        }
        // what's normal
        if ("yellow_lower" in s && "yellow" !in s && "mushy" !in s) out.add(Cause("aging", c.getString(R.string.pl_cause_aging), Verdict.NORMAL,
            c.getString(R.string.pl_why_aging), listOf(c.getString(R.string.pl_fix_pull_old))))
        if ("bumps" in s) {
            val sap = "sticky" in s || "white_fluff" in s || "bugs" in s
            out.add(Cause("aerial", c.getString(R.string.pl_cause_aerial), if (sap) Verdict.POSSIBLE else Verdict.NORMAL,
                c.getString(R.string.pl_why_aerial), listOf(c.getString(R.string.pl_fix_check_underside))))
            if (!sap) out.add(Cause("pests-no", c.getString(R.string.pl_cause_sapsuckers), Verdict.RULE_OUT, c.getString(R.string.pl_why_not_pests),
                listOf(c.getString(R.string.pl_fix_check_underside))))
        }
        return out.sortedBy { it.verdict.ordinal }
    }

    private fun it_ruleOut(b: Boolean) = b

    /** The whole diagnosis: the symptom checker plus the online disease checks that are switched on. Background only. */
    fun run(c: Context, plant: Plant?, a: Answers, closeUps: List<ScanPhoto>, weather: Weather.Report?): Report {
        val causes = ArrayList<Cause>()
        val sources = ArrayList<String>()
        val problems = ArrayList<String>()
        for (src in Sources.active(c, Sources.DIAGNOSE)) {
            try {
                when {
                    src.id == Sources.DX_CHECKER -> {
                        causes.addAll(check(c, plant, a, weather))
                        sources.add(src.name)
                    }
                    src.id == Sources.DX_PLANTNET -> {
                        val key = Sources.plantNetKey(c)
                        if (key.isEmpty() || closeUps.isEmpty()) continue
                        causes.addAll(plantNetDiseases(c, Identify.PLANTNET, key, closeUps, src.name))
                        sources.add(src.name)
                    }
                    src.kind == Sources.KIND_PLANTNET -> {
                        if (closeUps.isEmpty()) continue
                        causes.addAll(plantNetDiseases(c, src.url.ifEmpty { Identify.PLANTNET }, src.key, closeUps, src.name))
                        sources.add(src.name)
                    }
                    src.kind == Sources.KIND_PLANTID -> {
                        if (closeUps.isEmpty()) continue
                        causes.addAll(plantIdHealth(c, src.key, closeUps, src.name))
                        sources.add(src.name)
                    }
                }
            } catch (ex: Exception) {
                problems.add(src.name + ": " + (ex.message ?: ex.javaClass.simpleName))
            }
        }
        val list = causes.sortedBy { it.verdict.ordinal }
        val likely = list.filter { it.verdict == Verdict.LIKELY }
        val status = when {
            likely.any { it.serious } -> Report.ATTENTION
            likely.isNotEmpty() -> Report.STRESSED
            list.any { it.verdict == Verdict.POSSIBLE } -> Report.WATCH
            else -> Report.HEALTHY
        }
        val headline = when (status) {
            Report.ATTENTION -> c.getString(R.string.pl_dx_attention, likely.first().title.lowercase())
            Report.STRESSED -> c.getString(R.string.pl_dx_stressed, likely.first().title.lowercase())
            Report.WATCH -> c.getString(R.string.pl_dx_watch)
            else -> c.getString(R.string.pl_dx_healthy)
        }
        return Report(status, headline, list, sources, problems)
    }

    private fun verdictOf(score: Double) = when {
        score >= 0.5 -> Verdict.LIKELY
        score >= 0.15 -> Verdict.POSSIBLE
        else -> null
    }

    private fun plantNetDiseases(c: Context, base: String, key: String, photos: List<ScanPhoto>, source: String): List<Cause> {
        val url = base.trimEnd('/') + "/v2/diseases/identify?lang=en" + (if (key.isNotEmpty()) "&api-key=" + Net.enc(key) else "")
        val o = JSONObject(Net.postMultipart(url, photos.take(5).map { "organs" to "leaf" }, photos.take(5).map { "images" to it.file }))
        val a = o.optJSONArray("results") ?: return emptyList()
        return (0 until a.length()).mapNotNull { i ->
            val r = a.optJSONObject(i) ?: return@mapNotNull null
            val score = r.optDouble("score", 0.0)
            val v = verdictOf(score) ?: return@mapNotNull null
            val label = r.optString("label").ifEmpty { r.optString("description") }.ifEmpty { r.optString("name") }
            Cause("pn-" + r.optString("name"), label, v, c.getString(R.string.pl_why_seen_by, source, (score * 100).toInt()),
                listOf(c.getString(R.string.pl_fix_remove_leaves), c.getString(R.string.pl_fix_isolate)), source = source)
        }.take(3)
    }

    private fun plantIdHealth(c: Context, key: String, photos: List<ScanPhoto>, source: String): List<Cause> {
        val body = JSONObject().put("images", JSONArray(photos.take(5).map { Identify.base64(it.file) }))
        val o = JSONObject(Net.postJson("https://plant.id/api/v3/health_assessment?details=treatment,description", body.toString(), mapOf("Api-Key" to key)))
        val a = o.optJSONObject("result")?.optJSONObject("disease")?.optJSONArray("suggestions") ?: return emptyList()
        return (0 until a.length()).mapNotNull { i ->
            val r = a.optJSONObject(i) ?: return@mapNotNull null
            val score = r.optDouble("probability", 0.0)
            val v = verdictOf(score) ?: return@mapNotNull null
            val bio = r.optJSONObject("details")?.optJSONObject("treatment")?.optJSONArray("biological")
            val steps = bio?.let { b -> (0 until minOf(3, b.length())).map { b.optString(it) } } ?: emptyList()
            Cause("pid-$i", r.optString("name").replaceFirstChar { it.uppercase() }, v, c.getString(R.string.pl_why_seen_by, source, (score * 100).toInt()), steps, source = source)
        }.take(3)
    }

    /** An AI write-up of the diagnosis, from your own model or API key (off to start with). Background only. */
    fun writeUp(c: Context, plant: Plant?, report: Report, a: Answers, photo: java.io.File?): String? {
        if (!Sources.Ai.ready(c)) return null
        val facts = buildString {
            append("Plant: ").append(plant?.name ?: "unknown").append(" (").append(plant?.scientific ?: "").append(")\n")
            append("Lives: ").append(if (a.outdoors) "outdoors" else "indoors").append(", light ").append(a.light).append("\n")
            if (a.waterDays > 0) append("Watered every ").append(a.waterDays).append(" days\n")
            append("Noticed: ").append(a.symptoms.joinToString()).append("\n")
            if (a.note.isNotBlank()) append("Owner says: ").append(a.note).append("\n")
            append("Checker found: ").append(report.causes.joinToString("; ") { it.verdict.name.lowercase() + " " + it.title }).append("\n")
        }
        val prompt = "You are a careful gardener. In 4 to 6 short plain sentences, explain what is most likely going on with this plant " +
            "and what to do first, natural fixes before products. Say clearly what is a guess. Don't invent facts. Facts:\n$facts"
        return Ai.ask(c, prompt, photo)
    }
}
