package com.aionemu.gameserver.model.broker.filter;

import com.aionemu.gameserver.model.templates.item.ItemTemplate;

/**
 * Recipes and crafting are removed in the Battle Royale GameServer.
 *
 * @author Lost Academy Team & Durak
 */
public class BrokerRecipeFilter extends BrokerFilter {

	public BrokerRecipeFilter(int craftSkillId, int... masks) {
	}

	@Override
	public boolean accept(ItemTemplate template) {
		return false;
	}

}
