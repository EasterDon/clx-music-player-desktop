<script setup lang="ts">
import { computed, onMounted, reactive, ref } from "vue";
import { open } from "@tauri-apps/plugin-shell";
import { Message } from "@/util/message";
import { use_config_store, PlayMode } from "@/store/config";
import { app_version } from "@/config";
import {
  get_elevation_state,
  restart_as_admin,
  set_launch_as_administrator,
} from "@/tauri";
import { faqData } from "./faq";

const config_store = use_config_store();

const state = reactive({ app_info_modal: false, FAQ: false, tip: false });
const is_elevated = ref(false);
const launch_as_administrator = ref(false);

const version_update = computed(() => {
  const latest = config_store.app_info.app_version || app_version;
  return app_version !== latest;
});

const need_restart = computed(
  () => launch_as_administrator.value && !is_elevated.value,
);

const refresh_elevation = async () => {
  try {
    const s = await get_elevation_state();
    is_elevated.value = s.isElevated;
    launch_as_administrator.value = s.launchAsAdministrator;
  } catch {
    /* 非 Tauri 环境（如纯 Web 预览）忽略 */
  }
};

onMounted(refresh_elevation);

const on_set_launch_admin = async (enabled: boolean) => {
  if (launch_as_administrator.value === enabled) return;
  try {
    await set_launch_as_administrator(enabled);
    await refresh_elevation();
    if (enabled && !is_elevated.value) {
      Message.info(
        "已开启：请点击下方按钮以管理员重启，或下次启动时自动提升。",
      );
    } else if (!enabled && is_elevated.value) {
      Message.info("已关闭：请退出后按普通方式重新打开应用。");
    }
  } catch (e) {
    Message.error(e instanceof Error ? e.message : String(e));
  }
};

const on_restart_as_admin = async () => {
  try {
    Message.loading({
      content: "正在以管理员身份重新启动…",
      duration: 1000,
    });
    await restart_as_admin();
  } catch (e) {
    Message.error(e instanceof Error ? e.message : String(e));
  }
};

const to_download = () => {
  open(config_store.app_info.app_download_link);
};

/** 窄窗 minWidth(400) 下用视口约束，避免 Modal 溢出 */
const modal_width = "min(350px, calc(100vw - 24px))";
const faq_modal_width = "min(520px, calc(100vw - 24px))";
</script>

<template>
  <div>
    模式选择：
    <a-space>
      <a-tooltip content="聆听模式仅播放，如需自动演奏请切换为演奏模式">
        <icon-info-circle />
      </a-tooltip>
      <a-radio-group
        v-model="config_store.play_mode"
        type="button"
        size="small"
      >
        <a-radio :value="PlayMode.listen">聆听</a-radio>
        <a-radio :value="PlayMode.script">演奏</a-radio>
      </a-radio-group>
    </a-space>
  </div>

  <a-divider />

  <div>
    <a-typography-title :heading="5" class="section-title"
      >权限与启动</a-typography-title
    >
    <a-typography-paragraph type="secondary" class="admin-desc">
      如自动演奏未生效，可尝试使用管理员权限运行本软件。
    </a-typography-paragraph>
    <div class="admin-kv">
      <span>当前权限</span>
      <span :class="{ 'admin-kv--highlight': is_elevated }">
        {{ is_elevated ? "管理员" : "普通用户" }}
      </span>
    </div>
    <div class="admin-kv">
      <span>下次启动</span>
      <span :class="{ 'admin-kv--highlight': launch_as_administrator }">
        {{ launch_as_administrator ? "以管理员身份" : "普通用户" }}
      </span>
    </div>
    <div class="admin-toggle-label">以管理员身份启动</div>
    <a-radio-group
      :model-value="launch_as_administrator"
      type="button"
      size="small"
      class="admin-toggle"
      @change="(value) => on_set_launch_admin(value === true)"
    >
      <a-radio :value="false">关闭</a-radio>
      <a-radio :value="true">开启</a-radio>
    </a-radio-group>
    <a-button
      v-if="need_restart"
      type="primary"
      long
      class="admin-restart"
      @click="on_restart_as_admin"
    >
      立即以管理员重启
    </a-button>
  </div>

  <a-divider />
  <a-space direction="vertical">
    <div @click="state.FAQ = true" style="cursor: pointer">常见问题</div>
    <div @click="state.app_info_modal = true" style="cursor: pointer">
      <a-space>
        <a-badge :count="version_update ? 1 : 0" dot>软件信息</a-badge>
        <span v-if="version_update" style="color: gray"> 有更新 </span>
      </a-space>
    </div>
  </a-space>

  <div class="tip" @click="state.tip = true">开发者碎碎念</div>

  <a-modal
    v-model:visible="state.FAQ"
    :footer="false"
    :width="faq_modal_width"
  >
    <div class="faq-content">
      <a-typography>
        <template v-for="item in faqData" :key="item.id">
          <a-typography-title :heading="5">{{ item.title }}</a-typography-title>

          <template v-for="(contentItem, index) in item.content" :key="index">
            <template v-if="contentItem.type === 'text'">
              <a-typography-paragraph>
                {{ contentItem.value }}
              </a-typography-paragraph>
            </template>

            <template v-else-if="contentItem.type === 'link'">
              <a-typography-paragraph>
                <a-link :href="contentItem.href" target="_blank">
                  {{ contentItem.value }}
                </a-link>
              </a-typography-paragraph>
            </template>

            <template v-else-if="contentItem.type === 'strong'">
              <a-typography-paragraph bold>
                {{ contentItem.value }}
              </a-typography-paragraph>
            </template>
          </template>
        </template>
      </a-typography>
    </div>
  </a-modal>

  <a-modal
    v-model:visible="state.app_info_modal"
    :footer="false"
    :width="modal_width"
  >
    <div>
      <p>当前版本：{{ app_version }}</p>
      <p>最新版本：{{ config_store.app_info.app_version }}</p>
      <p>版本描述：{{ config_store.app_info.app_version_description }}</p>
      <p>
        前往更新：<a-button type="text" @click="to_download">专栏链接</a-button>
      </p>
    </div>
  </a-modal>
  <a-modal v-model:visible="state.tip" :footer="false" :width="modal_width">
    <p style="text-align: center">{{ config_store.app_info.announcement }}</p>
  </a-modal>
</template>

<style scoped lang="less">
.faq-content {
  height: clamp(200px, 70vh, 900px);
  overflow-y: auto;
  overscroll-behavior: none;
  scrollbar-width: none;

  /* 正文首行空两格；标题不缩进（FAQ 标题均为 heading=5） */
  :deep(div.arco-typography) {
    text-indent: 2em;
  }

  :deep(h5.arco-typography) {
    text-indent: 0;
  }
}

.tip {
  position: absolute;
  bottom: 20px;
  right: 20px;
  cursor: pointer;
  color: gray;
  font-size: small;
}

:deep(h5.arco-typography.section-title) {
  margin-bottom: 8px;
}

:deep(div.arco-typography.admin-desc) {
  font-size: 12px;
  margin-bottom: 12px;
}

.admin-kv {
  display: flex;
  justify-content: space-between;
  font-size: 13px;
  margin-bottom: 8px;
  color: rgba(0, 0, 0, 0.65);
}

.admin-kv--highlight {
  color: #fa2d48;
  font-weight: 600;
}

.admin-toggle-label {
  font-size: 12px;
  color: rgba(0, 0, 0, 0.45);
  margin: 8px 0 6px;
}

.admin-toggle {
  display: flex;
  width: 100%;

  :deep(.arco-radio-button) {
    flex: 1;
    text-align: center;
  }
}

.admin-restart {
  margin-top: 12px;
}
</style>
