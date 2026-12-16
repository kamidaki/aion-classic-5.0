package com.aionemu.gameserver.model.templates.mail;

/**
 * @author Lost Academy Group
 */
public interface IMailFormatter {

	MailPartType getType();

	String getFormattedString(MailPartType partType);

	String getParamValue(String name);
}
