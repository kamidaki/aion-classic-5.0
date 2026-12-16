package com.aionemu.gameserver.model.templates.battle_pass;

import java.util.Collections;
import java.util.LinkedHashSet;
import java.util.Locale;
import java.util.Set;

import javax.xml.bind.Unmarshaller;
import javax.xml.bind.annotation.XmlAccessType;
import javax.xml.bind.annotation.XmlAccessorType;
import javax.xml.bind.annotation.XmlAttribute;
import javax.xml.bind.annotation.XmlTransient;
import javax.xml.bind.annotation.XmlType;

/**
 * Reusable declarative filter used on both {@code <action><filter .../></action>} and
 * {@code <mission><bind .../></mission>} / {@code <sub_action><bind .../></sub_action>}.
 *
 * @author Lost Academy Group
 */
@XmlAccessorType(XmlAccessType.FIELD)
@XmlType(name = "BattlePassFilterTemplate")
public class BattlePassFilterTemplate {

	@XmlAttribute(name = "context")
	private BattlePassPlayContext context;

	@XmlAttribute(name = "map_ids")
	private String mapIdsRaw;

	@XmlAttribute(name = "zone_names")
	private String zoneNamesRaw;

	@XmlAttribute(name = "target_race")
	private String targetRaceRaw;

	@XmlAttribute(name = "npc_ids")
	private String npcIdsRaw;

	@XmlAttribute(name = "npc_ratings")
	private String npcRatingsRaw;

	@XmlAttribute(name = "item_ids")
	private String itemIdsRaw;

	@XmlAttribute(name = "item_qualities")
	private String itemQualitiesRaw;

	@XmlAttribute(name = "sources")
	private String sourcesRaw;

	@XmlAttribute(name = "chest_tiers")
	private String chestTiersRaw;

	@XmlAttribute(name = "damage_source")
	private String damageSourceRaw;

	@XmlAttribute(name = "required_skins")
	private String requiredSkinsRaw;

	@XmlAttribute(name = "storm_phase_min")
	private Integer stormPhaseMin;

	@XmlAttribute(name = "in_safe_zone")
	private Boolean inSafeZone;

	@XmlAttribute(name = "max_placement")
	private Integer maxPlacement;

	@XmlAttribute(name = "no_true_death")
	private Boolean noTrueDeath;

	@XmlAttribute(name = "min_kills_in_match")
	private Integer minKillsInMatch;

	@XmlAttribute(name = "min_chests_in_match")
	private Integer minChestsInMatch;

	@XmlAttribute(name = "min_regions_in_match")
	private Integer minRegionsInMatch;

	@XmlTransient
	private Set<Integer> mapIds = Collections.emptySet();
	@XmlTransient
	private Set<String> zoneNames = Collections.emptySet();
	@XmlTransient
	private String targetRace;
	@XmlTransient
	private Set<Integer> npcIds = Collections.emptySet();
	@XmlTransient
	private Set<String> npcRatings = Collections.emptySet();
	@XmlTransient
	private Set<Integer> itemIds = Collections.emptySet();
	@XmlTransient
	private Set<String> itemQualities = Collections.emptySet();
	@XmlTransient
	private Set<String> sources = Collections.emptySet();
	@XmlTransient
	private Set<String> chestTiers = Collections.emptySet();
	@XmlTransient
	private Set<String> damageSources = Collections.emptySet();
	@XmlTransient
	private Set<Integer> requiredSkins = Collections.emptySet();

	void afterUnmarshal(Unmarshaller u, Object parent) {
		compile();
	}

	public void compile() {
		this.mapIds = parseIntSet(mapIdsRaw);
		this.zoneNames = parseUpperCsvSet(zoneNamesRaw);
		this.targetRace = (targetRaceRaw != null && !targetRaceRaw.isBlank()) ? targetRaceRaw.trim().toUpperCase(Locale.ROOT) : null;
		this.npcIds = parseIntSet(npcIdsRaw);
		this.npcRatings = parseUpperCsvSet(npcRatingsRaw);
		this.itemIds = parseIntSet(itemIdsRaw);
		this.itemQualities = parseUpperCsvSet(itemQualitiesRaw);
		this.sources = parseUpperCsvSet(sourcesRaw);
		this.chestTiers = parseUpperCsvSet(chestTiersRaw);
		this.damageSources = parseUpperCsvSet(damageSourceRaw);
		this.requiredSkins = parseIntSet(requiredSkinsRaw);
	}

	private static Set<Integer> parseIntSet(String raw) {
		if (raw == null || raw.isBlank()) {
			return Collections.emptySet();
		}
		Set<Integer> out = new LinkedHashSet<>();
		for (String tok : raw.split("[,\\s]+")) {
			String t = tok.trim();
			if (!t.isEmpty()) {
				out.add(Integer.parseInt(t));
			}
		}
		return Collections.unmodifiableSet(out);
	}

	private static Set<String> parseUpperCsvSet(String raw) {
		if (raw == null || raw.isBlank()) {
			return Collections.emptySet();
		}
		Set<String> out = new LinkedHashSet<>();
		for (String tok : raw.split(",")) {
			String t = tok.trim();
			if (!t.isEmpty()) {
				out.add(t.toUpperCase(Locale.ROOT));
			}
		}
		return Collections.unmodifiableSet(out);
	}

	/**
	 * Merges an action-level base filter with a mission-level {@code <bind/>} override.
	 */
	public static BattlePassFilterTemplate merge(BattlePassFilterTemplate base, BattlePassFilterTemplate override) {
		if (base == null && override == null) {
			return new BattlePassFilterTemplate();
		}
		if (base == null) {
			override.compile();
			return override;
		}
		if (override == null) {
			base.compile();
			return base;
		}
		base.compile();
		override.compile();
		BattlePassFilterTemplate m = new BattlePassFilterTemplate();
		m.context = override.context != null ? override.context : base.context;
		m.mapIds = !override.mapIds.isEmpty() ? override.mapIds : base.mapIds;
		m.zoneNames = !override.zoneNames.isEmpty() ? override.zoneNames : base.zoneNames;
		m.targetRace = override.targetRace != null ? override.targetRace : base.targetRace;
		m.npcIds = !override.npcIds.isEmpty() ? override.npcIds : base.npcIds;
		m.npcRatings = !override.npcRatings.isEmpty() ? override.npcRatings : base.npcRatings;
		m.itemIds = !override.itemIds.isEmpty() ? override.itemIds : base.itemIds;
		m.itemQualities = !override.itemQualities.isEmpty() ? override.itemQualities : base.itemQualities;
		m.sources = !override.sources.isEmpty() ? override.sources : base.sources;
		m.chestTiers = !override.chestTiers.isEmpty() ? override.chestTiers : base.chestTiers;
		m.damageSources = !override.damageSources.isEmpty() ? override.damageSources : base.damageSources;
		m.requiredSkins = !override.requiredSkins.isEmpty() ? override.requiredSkins : base.requiredSkins;
		m.stormPhaseMin = override.stormPhaseMin != null ? override.stormPhaseMin : base.stormPhaseMin;
		m.inSafeZone = override.inSafeZone != null ? override.inSafeZone : base.inSafeZone;
		m.maxPlacement = override.maxPlacement != null ? override.maxPlacement : base.maxPlacement;
		m.noTrueDeath = override.noTrueDeath != null ? override.noTrueDeath : base.noTrueDeath;
		m.minKillsInMatch = override.minKillsInMatch != null ? override.minKillsInMatch : base.minKillsInMatch;
		m.minChestsInMatch = override.minChestsInMatch != null ? override.minChestsInMatch : base.minChestsInMatch;
		m.minRegionsInMatch = override.minRegionsInMatch != null ? override.minRegionsInMatch : base.minRegionsInMatch;
		return m;
	}

	public BattlePassPlayContext getContext() { return context; }
	public Set<Integer> getMapIds() { return mapIds; }
	public Set<String> getZoneNames() { return zoneNames; }
	public String getTargetRace() { return targetRace; }
	public Set<Integer> getNpcIds() { return npcIds; }
	public Set<String> getNpcRatings() { return npcRatings; }
	public Set<Integer> getItemIds() { return itemIds; }
	public Set<String> getItemQualities() { return itemQualities; }
	public Set<String> getSources() { return sources; }
	public Set<String> getChestTiers() { return chestTiers; }
	public Set<String> getDamageSources() { return damageSources; }
	public Set<Integer> getRequiredSkins() { return requiredSkins; }
	public Integer getStormPhaseMin() { return stormPhaseMin; }
	public Boolean getInSafeZone() { return inSafeZone; }
	public Integer getMaxPlacement() { return maxPlacement; }
	public Boolean getNoTrueDeath() { return noTrueDeath; }
	public Integer getMinKillsInMatch() { return minKillsInMatch; }
	public Integer getMinChestsInMatch() { return minChestsInMatch; }
	public Integer getMinRegionsInMatch() { return minRegionsInMatch; }
}
