package com.aionemu.commons.database;

import java.sql.CallableStatement;
import java.sql.SQLException;

/**
 * @author Lost Academy Group
 */
public interface CallReadStH extends ReadStH {

	/**
	 * @param stmt
	 * @throws SQLException
	 */
	public void setParams(CallableStatement stmt) throws SQLException;
}
