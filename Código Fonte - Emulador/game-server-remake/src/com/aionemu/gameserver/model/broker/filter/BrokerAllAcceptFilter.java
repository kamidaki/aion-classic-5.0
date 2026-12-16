package com.aionemu.gameserver.model.broker.filter;

import com.aionemu.gameserver.model.templates.item.ItemTemplate;

/**
 * @author Lost Academy Group
 */
public class BrokerAllAcceptFilter extends BrokerFilter {

	@Override
	public boolean accept(ItemTemplate template) {
		return true;
	}
}
