package com.aionemu.gameserver.network.aion.serverpackets;

/**
 * @deprecated Use {@link SM_AVATAR_PRESENCE_INIT} instead.
 * @author Lost Academy Group
 */
@Deprecated
public class SM_UNK_0197 extends SM_AVATAR_PRESENCE_INIT {
    public SM_UNK_0197(int objectId) {
        super(objectId);
    }

    public SM_UNK_0197() {
        super(0);
    }
}
