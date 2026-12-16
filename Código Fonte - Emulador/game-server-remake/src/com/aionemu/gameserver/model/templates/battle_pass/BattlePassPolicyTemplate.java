package com.aionemu.gameserver.model.templates.battle_pass;

import java.time.ZoneId;
import java.util.Collections;
import java.util.EnumSet;
import java.util.Locale;
import java.util.Set;

import javax.xml.bind.Unmarshaller;
import javax.xml.bind.annotation.XmlAccessType;
import javax.xml.bind.annotation.XmlAccessorType;
import javax.xml.bind.annotation.XmlAttribute;
import javax.xml.bind.annotation.XmlTransient;
import javax.xml.bind.annotation.XmlType;

/**
 * @author Lost Academy Group
 */
@XmlAccessorType(XmlAccessType.FIELD)
@XmlType(name = "BattlePassPolicyTemplate")
public class BattlePassPolicyTemplate {

	@XmlAttribute(name = "profile", required = true)
	private BattlePassProfile profile = BattlePassProfile.MMORPG;

	@XmlAttribute(name = "timezone")
	private String timezone = "America/Sao_Paulo";

	@XmlAttribute(name = "allow_same_race_pvp")
	private boolean allowSameRacePvp = false;

	@XmlAttribute(name = "pvp_antifeed_cooldown_sec")
	private int pvpAntiFeedCooldownSec = 300;

	@XmlAttribute(name = "required_context")
	private BattlePassPlayContext requiredContext = BattlePassPlayContext.ANY;

	@XmlAttribute(name = "forbidden_triggers")
	private String forbiddenTriggersRaw;

	@XmlAttribute(name = "min_unique_skins_per_season")
	private int minUniqueSkinsPerSeason = 0;

	@XmlAttribute(name = "wings_only_final_tier")
	private boolean wingsOnlyFinalTier = false;

	@XmlAttribute(name = "exclusivity_months")
	private int exclusivityMonths = 3;

	@XmlTransient
	private Set<BattlePassTrigger> forbiddenTriggers = Collections.emptySet();

	@XmlTransient
	private ZoneId zoneId = ZoneId.of("America/Sao_Paulo");

	void afterUnmarshal(Unmarshaller u, Object parent) {
		this.zoneId = ZoneId.of(timezone != null && !timezone.isBlank() ? timezone.trim() : "America/Sao_Paulo");
		if (forbiddenTriggersRaw != null && !forbiddenTriggersRaw.isBlank()) {
			EnumSet<BattlePassTrigger> set = EnumSet.noneOf(BattlePassTrigger.class);
			for (String tok : forbiddenTriggersRaw.split("[,\\s]+")) {
				String trimmed = tok.trim();
				if (!trimmed.isEmpty()) {
					set.add(BattlePassTrigger.valueOf(trimmed.toUpperCase(Locale.ROOT)));
				}
			}
			this.forbiddenTriggers = Collections.unmodifiableSet(set);
		} else {
			this.forbiddenTriggers = Collections.emptySet();
		}
	}

	public BattlePassProfile getProfile() {
		return profile;
	}

	public boolean isBattleRoyale() {
		return profile == BattlePassProfile.BATTLE_ROYALE;
	}

	public String getTimezone() {
		return timezone;
	}

	public ZoneId getZoneId() {
		return zoneId != null ? zoneId : ZoneId.of("America/Sao_Paulo");
	}

	public boolean isAllowSameRacePvp() {
		return allowSameRacePvp;
	}

	public int getPvpAntiFeedCooldownSec() {
		return Math.max(0, pvpAntiFeedCooldownSec);
	}

	public BattlePassPlayContext getRequiredContext() {
		return requiredContext != null ? requiredContext : BattlePassPlayContext.ANY;
	}

	public Set<BattlePassTrigger> getForbiddenTriggers() {
		return forbiddenTriggers;
	}

	public int getMinUniqueSkinsPerSeason() {
		return Math.max(0, minUniqueSkinsPerSeason);
	}

	public boolean isWingsOnlyFinalTier() {
		return wingsOnlyFinalTier;
	}

	public int getExclusivityMonths() {
		return Math.max(0, exclusivityMonths);
	}
}
