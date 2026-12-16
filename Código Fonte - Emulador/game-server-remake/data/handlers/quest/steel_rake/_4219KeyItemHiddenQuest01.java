package quest.steel_rake;

import com.aionemu.gameserver.model.gameobjects.player.Player;
import com.aionemu.gameserver.questEngine.handlers.AbstractQuestHandler;
import com.aionemu.gameserver.questEngine.model.QuestEnv;
import com.aionemu.gameserver.questEngine.model.QuestState;
import com.aionemu.gameserver.questEngine.model.QuestStatus;
import com.aionemu.gameserver.services.QuestService;

/**
 * Steel Rake Key Item Hidden Quest 4219.
 *
 * @author Lost Academy Group
 */
public class _4219KeyItemHiddenQuest01 extends AbstractQuestHandler {

	private static final int[] KEY_ITEMS = { 185000077, 185000078 };

	public _4219KeyItemHiddenQuest01() {
		super(4219);
	}

	@Override
	public void register() {
		for (int itemId : KEY_ITEMS) {
			qe.registerOnGetItem(itemId, questId);
		}
	}

	@Override
	public boolean onGetItemEvent(QuestEnv env) {
		Player player = env.getPlayer();
		QuestState qs = player.getQuestStateList().getQuestState(questId);
		if (qs == null || qs.isStartable()) {
			QuestService.startQuest(env);
			qs = player.getQuestStateList().getQuestState(questId);
		}
		if (qs != null && qs.getStatus() == QuestStatus.START) {
			boolean hasAll = true;
			for (int itemId : KEY_ITEMS) {
				if (player.getInventory().getItemCountByItemId(itemId) < 1) {
					hasAll = false;
					break;
				}
			}
			if (hasAll) {
				qs.setStatus(QuestStatus.REWARD);
				QuestService.finishQuest(env);
			}
			return true;
		}
		return false;
	}
}
