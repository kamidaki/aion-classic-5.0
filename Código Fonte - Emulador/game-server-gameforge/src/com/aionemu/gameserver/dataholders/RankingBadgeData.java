package com.aionemu.gameserver.dataholders;

import java.util.ArrayList;
import java.util.Collections;
import java.util.HashMap;
import java.util.List;
import java.util.Map;

import javax.xml.bind.Unmarshaller;
import javax.xml.bind.annotation.XmlAccessType;
import javax.xml.bind.annotation.XmlAccessorType;
import javax.xml.bind.annotation.XmlAttribute;
import javax.xml.bind.annotation.XmlElement;
import javax.xml.bind.annotation.XmlRootElement;
import javax.xml.bind.annotation.XmlTransient;
import javax.xml.bind.annotation.XmlType;

/**
 * Canonical Classic 5.0 ranking badges imported from world/client_ranking_badge.xml (ranking/ranking_badges.xml).
 *
 * @author Lost Academy Group
 */
@XmlRootElement(name = "ranking_badges")
@XmlAccessorType(XmlAccessType.FIELD)
public class RankingBadgeData {

	@XmlElement(name = "badge")
	private List<RankingBadgeTemplate> badges = new ArrayList<>();

	@XmlTransient
	private final Map<Integer, RankingBadgeTemplate> byId = new HashMap<>();

	@XmlTransient
	private final Map<Long, RankingBadgeTemplate> byRankIdAndTier = new HashMap<>();

	void afterUnmarshal(Unmarshaller u, Object parent) {
		if (badges != null) {
			for (RankingBadgeTemplate badge : badges) {
				byId.put(badge.getId(), badge);
				byRankIdAndTier.put(key(badge.getRankId(), badge.getBadgeTier()), badge);
			}
		}
		badges = null;
	}

	private static long key(int rankId, int tier) {
		return (((long) rankId) << 32) | (tier & 0xFFFFFFFFL);
	}

	public RankingBadgeTemplate getById(int id) {
		return byId.get(id);
	}

	public RankingBadgeTemplate getByRankIdAndTier(int rankId, int tier) {
		return byRankIdAndTier.get(key(rankId, tier));
	}

	/**
	 * Resolves the canonical Classic 5.0 badge template for a Combat Talent ranking tab (1000..1003) and rank position.
	 */
	public RankingBadgeTemplate resolveBadgeForRank(int rankingType, int rank) {
		if (rank <= 0)
			return null;
		int rankId = switch (rankingType) {
			case 1000 -> 1;
			case 1001 -> 2;
			case 1002 -> 3;
			case 1003 -> 4;
			default -> 0;
		};
		if (rankId == 0)
			return null;
		int tier;
		if (rank == 1)
			tier = 1;
		else if (rank <= 3)
			tier = 2;
		else if (rank <= 10)
			tier = 3;
		else if (rank <= 30)
			tier = 4;
		else if (rank <= 100)
			tier = 5;
		else if (rank <= 300)
			tier = 6;
		else
			return null;
		return getByRankIdAndTier(rankId, tier);
	}

	public Map<Integer, RankingBadgeTemplate> getAll() {
		return Collections.unmodifiableMap(byId);
	}

	public int size() {
		return byId.size();
	}

	@XmlAccessorType(XmlAccessType.FIELD)
	@XmlType(name = "RankingBadgeTemplate")
	public static class RankingBadgeTemplate {

		@XmlAttribute(required = true)
		private int id;

		@XmlAttribute(required = true)
		private String name;

		@XmlAttribute(name = "rank_id", required = true)
		private int rankId;

		@XmlAttribute(name = "badge_tier", required = true)
		private int badgeTier;

		@XmlAttribute(name = "expire_time", required = true)
		private int expireTime;

		@XmlAttribute
		private String preset;

		@XmlAttribute(name = "realtime_tier_value")
		private int realtimeTierValue;

		public int getId() {
			return id;
		}

		public String getName() {
			return name;
		}

		public int getRankId() {
			return rankId;
		}

		public int getBadgeTier() {
			return badgeTier;
		}

		public int getExpireTime() {
			return expireTime;
		}

		public String getPreset() {
			return preset;
		}

		public int getRealtimeTierValue() {
			return realtimeTierValue;
		}
	}
}
