package com.aionemu.gameserver.services.player;

import java.util.Collections;
import java.util.Locale;
import java.util.Set;

import com.aionemu.gameserver.model.templates.battle_pass.BattlePassPlayContext;
import com.aionemu.gameserver.model.templates.battle_pass.BattlePassTrigger;

/**
 * Immutable normalized gameplay event evaluated by {@link BattlePassEventDispatcher}.
 * Built strictly from verified server-side gameplay hooks (never from trades, mail, warehouse,
 * Aion Look Shop, duels, or self/same-account interactions).
 *
 * @author Lost Academy Group
 */
public record BattlePassEvent(
	BattlePassTrigger trigger,
	BattlePassPlayContext context,
	int playerId,
	long timestampMs,
	int amount,
	int mapId,
	String zoneName,
	String actorRace,
	String targetRace,
	int victimId,
	int npcId,
	String npcRating,
	int itemId,
	String itemQuality,
	String source,
	String chestTier,
	String damageSource,
	Set<Integer> equippedSkins,
	int stormPhase,
	Boolean inSafeZone,
	int placement,
	boolean noTrueDeath,
	int matchKills,
	int matchChests,
	int matchRegions
) {
	public BattlePassEvent {
		zoneName = normUpper(zoneName);
		actorRace = normUpper(actorRace);
		targetRace = normUpper(targetRace);
		npcRating = normUpper(npcRating);
		itemQuality = normUpper(itemQuality);
		source = normUpper(source);
		chestTier = normUpper(chestTier);
		damageSource = normUpper(damageSource);
		equippedSkins = equippedSkins == null ? Collections.emptySet() : equippedSkins;
		amount = Math.max(0, amount);
	}

	private static String normUpper(String s) {
		return (s == null || s.isBlank()) ? "" : s.trim().toUpperCase(Locale.ROOT);
	}

	public static Builder builder(BattlePassTrigger trigger, int playerId) {
		return new Builder(trigger, playerId);
	}

	public static final class Builder {
		private final BattlePassTrigger trigger;
		private final int playerId;
		private BattlePassPlayContext context = BattlePassPlayContext.OPEN_WORLD;
		private long timestampMs = System.currentTimeMillis();
		private int amount = 1;
		private int mapId = 0;
		private String zoneName = "";
		private String actorRace = "";
		private String targetRace = "";
		private int victimId = 0;
		private int npcId = 0;
		private String npcRating = "";
		private int itemId = 0;
		private String itemQuality = "";
		private String source = "";
		private String chestTier = "";
		private String damageSource = "";
		private Set<Integer> equippedSkins = Collections.emptySet();
		private int stormPhase = 0;
		private Boolean inSafeZone = null;
		private int placement = 0;
		private boolean noTrueDeath = false;
		private int matchKills = 0;
		private int matchChests = 0;
		private int matchRegions = 0;

		private Builder(BattlePassTrigger trigger, int playerId) {
			this.trigger = trigger;
			this.playerId = playerId;
		}

		public Builder context(BattlePassPlayContext context) { this.context = context != null ? context : BattlePassPlayContext.OPEN_WORLD; return this; }
		public Builder timestampMs(long timestampMs) { this.timestampMs = timestampMs; return this; }
		public Builder amount(int amount) { this.amount = amount; return this; }
		public Builder mapId(int mapId) { this.mapId = mapId; return this; }
		public Builder zoneName(String zoneName) { this.zoneName = zoneName; return this; }
		public Builder actorRace(String actorRace) { this.actorRace = actorRace; return this; }
		public Builder targetRace(String targetRace) { this.targetRace = targetRace; return this; }
		public Builder victimId(int victimId) { this.victimId = victimId; return this; }
		public Builder npcId(int npcId) { this.npcId = npcId; return this; }
		public Builder npcRating(String npcRating) { this.npcRating = npcRating; return this; }
		public Builder itemId(int itemId) { this.itemId = itemId; return this; }
		public Builder itemQuality(String itemQuality) { this.itemQuality = itemQuality; return this; }
		public Builder source(String source) { this.source = source; return this; }
		public Builder chestTier(String chestTier) { this.chestTier = chestTier; return this; }
		public Builder damageSource(String damageSource) { this.damageSource = damageSource; return this; }
		public Builder equippedSkins(Set<Integer> equippedSkins) { this.equippedSkins = equippedSkins != null ? equippedSkins : Collections.emptySet(); return this; }
		public Builder stormPhase(int stormPhase) { this.stormPhase = stormPhase; return this; }
		public Builder inSafeZone(Boolean inSafeZone) { this.inSafeZone = inSafeZone; return this; }
		public Builder placement(int placement) { this.placement = placement; return this; }
		public Builder noTrueDeath(boolean noTrueDeath) { this.noTrueDeath = noTrueDeath; return this; }
		public Builder matchKills(int matchKills) { this.matchKills = matchKills; return this; }
		public Builder matchChests(int matchChests) { this.matchChests = matchChests; return this; }
		public Builder matchRegions(int matchRegions) { this.matchRegions = matchRegions; return this; }

		public BattlePassEvent build() {
			return new BattlePassEvent(
				trigger, context, playerId, timestampMs, amount, mapId, zoneName,
				actorRace, targetRace, victimId, npcId, npcRating, itemId, itemQuality,
				source, chestTier, damageSource, equippedSkins, stormPhase, inSafeZone,
				placement, noTrueDeath, matchKills, matchChests, matchRegions
			);
		}
	}
}
