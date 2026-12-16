package quest.pandaemonium;

import static com.aionemu.gameserver.model.DialogAction.*;

import com.aionemu.gameserver.model.DialogPage;
import com.aionemu.gameserver.model.gameobjects.player.Player;
import com.aionemu.gameserver.questEngine.handlers.AbstractQuestHandler;
import com.aionemu.gameserver.questEngine.model.QuestEnv;
import com.aionemu.gameserver.questEngine.model.QuestState;
import com.aionemu.gameserver.questEngine.model.QuestStatus;

/**
 * Classic 5.0 Memories Armor-to-Outfit Exchange Quest 29101.
 *
 * @author Lost Academy Group
 */
public class _29101EliteArchonCenturionsMemories extends AbstractQuestHandler {

	private static final int NPC_ID = 204288;
	private static final int[][] ARMOR_SETS = {
		{ 110100997, 111100890, 112100848, 113100903, 114100929 },
		{ 110300946, 111300895, 112300846, 113300916, 114300950 },
		{ 110500914, 111500881, 112500833, 113500886, 114500893 },
		{ 110600894, 111600873, 112600848, 113600857, 114600852 }
	};
	private static final int[] FAIL_PAGES = { SELECT1_1, SELECT1_2, SELECT1_3, SELECT1_4 };

	public _29101EliteArchonCenturionsMemories() {
		super(29101);
	}

	@Override
	public void register() {
		qe.registerQuestNpc(NPC_ID).addOnQuestStart(questId);
		qe.registerQuestNpc(NPC_ID).addOnTalkEvent(questId);
	}

	@Override
	public boolean onDialogEvent(QuestEnv env) {
		Player player = env.getPlayer();
		QuestState qs = player.getQuestStateList().getQuestState(questId);
		int dialogActionId = env.getDialogActionId();
		if (env.getTargetId() != NPC_ID) {
			return false;
		}
		if (qs == null || qs.isStartable()) {
			if (dialogActionId == QUEST_SELECT) {
				return sendQuestDialog(env, 4762);
			}
			return sendQuestStartDialog(env);
		}
		if (qs.getStatus() == QuestStatus.START) {
			switch (dialogActionId) {
				case QUEST_SELECT:
					return sendQuestDialog(env, 1011);
				case SELECT1_1_1:
				case SELECT1_2_1:
				case SELECT1_3_1:
				case SELECT1_4_1:
					return sendQuestDialog(env, dialogActionId);
				case SETPRO1:
					return handleExchange(env, qs, 0);
				case SETPRO2:
					return handleExchange(env, qs, 1);
				case SETPRO3:
					return handleExchange(env, qs, 2);
				case SETPRO4:
					return handleExchange(env, qs, 3);
			}
		} else if (qs.getStatus() == QuestStatus.REWARD) {
			return sendQuestEndDialog(env);
		}
		return false;
	}

	private boolean handleExchange(QuestEnv env, QuestState qs, int setIdx) {
		Player player = env.getPlayer();
		int[] items = ARMOR_SETS[setIdx];
		for (int itemId : items) {
			if (player.getInventory().getItemCountByItemId(itemId) < 1) {
				return sendQuestDialog(env, FAIL_PAGES[setIdx]);
			}
		}
		for (int itemId : items) {
			removeQuestItem(env, itemId, 1);
		}
		qs.setStatus(QuestStatus.REWARD);
		qs.setRewardGroup(setIdx);
		updateQuestStatus(env);
		return sendQuestDialog(env, DialogPage.getRewardPageByIndex(setIdx).id());
	}
}
