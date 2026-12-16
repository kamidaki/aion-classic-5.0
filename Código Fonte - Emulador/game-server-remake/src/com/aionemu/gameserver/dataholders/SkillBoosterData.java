package com.aionemu.gameserver.dataholders;

import java.util.ArrayList;
import java.util.Collections;
import java.util.HashMap;
import java.util.List;
import java.util.Map;

import javax.xml.bind.Unmarshaller;
import javax.xml.bind.annotation.XmlAccessType;
import javax.xml.bind.annotation.XmlAccessorType;
import javax.xml.bind.annotation.XmlElement;
import javax.xml.bind.annotation.XmlRootElement;
import javax.xml.bind.annotation.XmlTransient;

import com.aionemu.gameserver.skillengine.model.SkillBoosterTemplate;

/**
 * Static data holder for Classic 5.0 skill booster rules (skills/skill_boosters.xml).
 *
 * @author Lost Academy Group
 */
@XmlRootElement(name = "skill_boosters")
@XmlAccessorType(XmlAccessType.FIELD)
public class SkillBoosterData {

	@XmlElement(name = "skill_booster")
	private List<SkillBoosterTemplate> entries;

	@XmlTransient
	private Map<Integer, List<SkillBoosterTemplate>> bySkillId = Collections.emptyMap();

	@XmlTransient
	private SkillBoosterTemplate[][] bySkillIdArray = new SkillBoosterTemplate[0][];

	void afterUnmarshal(Unmarshaller u, Object parent) {
		if (entries == null || entries.isEmpty()) {
			bySkillId = Collections.emptyMap();
			bySkillIdArray = new SkillBoosterTemplate[0][];
			entries = null;
			return;
		}
		Map<Integer, List<SkillBoosterTemplate>> map = new HashMap<>();
		int maxSkillId = 0;
		for (SkillBoosterTemplate entry : entries) {
			int sid = entry.getSkillId();
			if (sid > maxSkillId && sid <= 65535)
				maxSkillId = sid;
			map.computeIfAbsent(sid, _ -> new ArrayList<>(2)).add(entry);
		}
		SkillBoosterTemplate[][] arr = new SkillBoosterTemplate[maxSkillId + 1][];
		for (Map.Entry<Integer, List<SkillBoosterTemplate>> e : map.entrySet()) {
			int sid = e.getKey();
			if (sid >= 0 && sid < arr.length) {
				arr[sid] = e.getValue().toArray(SkillBoosterTemplate[]::new);
			}
		}
		bySkillId = map;
		bySkillIdArray = arr;
		entries = null;
	}

	public List<SkillBoosterTemplate> getBoostersForSkill(int skillId) {
		return bySkillId.getOrDefault(skillId, Collections.emptyList());
	}

	/** Zero-boxing hot-path lookup for skill combat calculations. */
	public SkillBoosterTemplate[] getBoostersArrayForSkill(int skillId) {
		if (skillId >= 0 && skillId < bySkillIdArray.length)
			return bySkillIdArray[skillId];
		List<SkillBoosterTemplate> fallback = bySkillId.get(skillId);
		return fallback != null ? fallback.toArray(SkillBoosterTemplate[]::new) : null;
	}

	public int size() {
		int count = 0;
		for (List<SkillBoosterTemplate> list : bySkillId.values())
			count += list.size();
		return count;
	}
}
