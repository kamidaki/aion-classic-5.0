package com.aionemu.gameserver.dataholders;

import java.util.ArrayList;
import java.util.Collections;
import java.util.LinkedHashMap;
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
 * Canonical Classic 5.0 Login Reward Events imported from PC/client_login_event.xml (login_event/login_events.xml).
 *
 * @author Lost Academy Group
 */
@XmlRootElement(name = "login_events")
@XmlAccessorType(XmlAccessType.FIELD)
public class LoginEventData {

	@XmlElement(name = "event")
	private List<LoginEventTemplate> events = new ArrayList<>();

	@XmlTransient
	private final Map<Integer, LoginEventTemplate> byId = new LinkedHashMap<>();

	@XmlTransient
	private List<LoginEventTemplate> activeEvents = Collections.emptyList();

	void afterUnmarshal(Unmarshaller u, Object parent) {
		List<LoginEventTemplate> actives = new ArrayList<>();
		if (events != null) {
			for (LoginEventTemplate event : events) {
				event.index();
				byId.put(event.getId(), event);
				if (event.isActive()) {
					actives.add(event);
				}
			}
		}
		activeEvents = Collections.unmodifiableList(actives);
		events = null;
	}

	public LoginEventTemplate getEvent(int eventId) {
		return byId.get(eventId);
	}

	public List<LoginEventTemplate> getActiveEvents() {
		return activeEvents;
	}

	public int size() {
		return byId.size();
	}

	@XmlAccessorType(XmlAccessType.FIELD)
	@XmlType(name = "LoginEventTemplate")
	public static class LoginEventTemplate {

		@XmlAttribute(required = true)
		private int id;

		@XmlAttribute(required = true)
		private String name;

		@XmlAttribute(name = "attend_type", required = true)
		private int attendType;

		@XmlAttribute(name = "replenish_cost_type", required = true)
		private String replenishCostType;

		@XmlAttribute(name = "replenish_cost", required = true)
		private long replenishCost;

		@XmlAttribute(name = "replenish_item_id")
		private int replenishItemId;

		@XmlAttribute(required = true)
		private boolean active;

		@XmlAttribute(name = "start_date")
		private String startDate;

		@XmlAttribute(name = "end_date")
		private String endDate;

		@XmlElement(name = "day")
		private List<DayReward> days = new ArrayList<>();

		@XmlElement(name = "inarow")
		private List<InarowReward> inarows = new ArrayList<>();

		void index() {
			days = days == null ? Collections.emptyList() : Collections.unmodifiableList(days);
			inarows = inarows == null ? Collections.emptyList() : Collections.unmodifiableList(inarows);
		}

		public int getId() {
			return id;
		}

		public String getName() {
			return name;
		}

		public int getAttendType() {
			return attendType;
		}

		public String getReplenishCostType() {
			return replenishCostType == null ? "none" : replenishCostType;
		}

		public long getReplenishCost() {
			return replenishCost;
		}

		public int getReplenishItemId() {
			return replenishItemId;
		}

		public boolean isActive() {
			return active;
		}

		public String getStartDate() {
			return startDate;
		}

		public String getEndDate() {
			return endDate;
		}

		/**
		 * Matches Game.dll 0x1802AFD90 / PC/client_login_event.xml:
		 * - PC_basic (attendType == 5) never supports replenish.
		 * - type "item" requires replenish_item_id > 0 and replenish_cost > 0.
		 * - type "qina"/"kinah"/"quna" requires replenish_cost > 0.
		 * - type "none" (including all official GameForge EU world_europe_* events) never supports replenish.
		 */
		public boolean supportsReplenish() {
			if (attendType == 5)
				return false;
			String t = getReplenishCostType().toLowerCase(java.util.Locale.ROOT);
			if (t.isEmpty() || t.equals("none") || replenishCost <= 0)
				return false;
			if (t.equals("item"))
				return replenishItemId > 0;
			return t.equals("qina") || t.equals("kinah") || t.equals("quna");
		}

		public List<DayReward> getDays() {
			return days;
		}

		public DayReward getDay(int oneBasedDay) {
			if (oneBasedDay < 1 || oneBasedDay > days.size())
				return null;
			return days.get(oneBasedDay - 1);
		}

		public List<InarowReward> getInarows() {
			return inarows;
		}
	}

	@XmlAccessorType(XmlAccessType.FIELD)
	@XmlType(name = "LoginEventDayReward")
	public static class DayReward {

		@XmlAttribute(required = true)
		private int number;

		@XmlAttribute(name = "item_id", required = true)
		private int itemId;

		@XmlAttribute(required = true)
		private long count;

		@XmlAttribute(name = "min_level", required = true)
		private int minLevel;

		public int getNumber() {
			return number;
		}

		public int getItemId() {
			return itemId;
		}

		public long getCount() {
			return count;
		}

		public int getMinLevel() {
			return minLevel;
		}
	}

	@XmlAccessorType(XmlAccessType.FIELD)
	@XmlType(name = "LoginEventInarowReward")
	public static class InarowReward {

		@XmlAttribute(required = true)
		private int index;

		@XmlAttribute(name = "required_days", required = true)
		private int requiredDays;

		@XmlAttribute(name = "item_id", required = true)
		private int itemId;

		@XmlAttribute(required = true)
		private long count;

		public int getIndex() {
			return index;
		}

		public int getRequiredDays() {
			return requiredDays;
		}

		public int getItemId() {
			return itemId;
		}

		public long getCount() {
			return count;
		}
	}
}
