<template>
  <n-modal
    :show="remoteStore.editVisible"
    preset="card"
    :title="editingId ? '编辑远程连接' : '新建远程连接'"
    style="width: 620px"
    :mask-closable="false"
    @update:show="(v: boolean) => !v && remoteStore.closeEditor()"
  >
    <div class="remote-edit-body">
      <div class="remote-edit-section">
        <div class="remote-edit-section-title">基本设置</div>
        <n-form
          label-placement="top"
          size="small"
          :show-feedback="false"
          class="remote-edit-form"
        >
          <div class="remote-edit-grid remote-edit-grid-2">
            <n-form-item label="协议">
              <n-select v-model:value="form.protocol" :options="protocolOptions" />
            </n-form-item>
            <n-form-item label="名称">
              <n-input v-model:value="form.name" placeholder="显示名称，例如：Macmini 测试机" />
            </n-form-item>
          </div>
          <div class="remote-edit-grid remote-edit-grid-2">
            <n-form-item label="主机">
              <n-input v-model:value="form.host" placeholder="IP 或域名，例如 192.168.2.6" />
            </n-form-item>
            <n-form-item label="端口">
              <n-input-number
                v-model:value="form.port"
                class="remote-field-full"
                :min="0"
                :max="65535"
                :show-button="false"
                :placeholder="`默认 ${defaultPort}`"
              />
            </n-form-item>
          </div>
          <div class="remote-edit-grid remote-edit-grid-2">
            <n-form-item label="用户名">
              <n-input v-model:value="form.username" placeholder="登录用户名" />
            </n-form-item>
            <n-form-item label="密码">
              <n-input
                v-model:value="form.password"
                type="password"
                show-password-on="click"
                :placeholder="editingId ? '留空表示不修改已保存的密码' : '登录密码'"
              />
            </n-form-item>
          </div>
          <div v-if="form.protocol === 'smb' || form.protocol === 'rsync'" class="remote-edit-grid remote-edit-grid-2">
            <n-form-item :label="form.protocol === 'rsync' ? '模块名' : '共享名'">
              <n-input
                v-model:value="form.share"
                :placeholder="form.protocol === 'rsync' ? 'Rsync 模块名，例如 remote-test' : 'SMB 共享名称，例如 remote-test'"
              />
            </n-form-item>
            <n-form-item label="根目录">
              <n-input v-model:value="form.root" placeholder="共享/模块内子目录（可留空），例如 /" />
            </n-form-item>
          </div>
          <div v-else class="remote-edit-grid remote-edit-grid-1">
            <n-form-item label="根目录">
              <n-input v-model:value="form.root" :placeholder="rootPlaceholder" />
            </n-form-item>
          </div>
        </n-form>
      </div>

      <div class="remote-edit-section">
        <div class="remote-edit-section-title">超时与代理</div>
        <n-form
          label-placement="top"
          size="small"
          :show-feedback="false"
          class="remote-edit-form"
        >
          <div class="remote-edit-grid remote-edit-grid-2">
            <n-form-item label="连接超时（秒）">
              <n-input-number
                v-model:value="form.timeoutSeconds"
                class="remote-field-full"
                :min="1"
                :max="600"
                :step="1"
                :show-button="true"
              />
            </n-form-item>
            <n-form-item label="代理类型">
              <n-select v-model:value="form.proxyType" :options="proxyOptions" />
            </n-form-item>
          </div>
          <div class="remote-timeout-hint">超过该时间未连接成功则中止连接（默认 15 秒）</div>
          <template v-if="form.proxyType !== 'none'">
            <div class="remote-edit-grid remote-edit-grid-2">
              <n-form-item label="代理主机">
                <n-input v-model:value="form.proxyHost" placeholder="例如 127.0.0.1" />
              </n-form-item>
              <n-form-item label="代理端口">
                <n-input-number
                  v-model:value="form.proxyPort"
                  class="remote-field-full"
                  :min="0"
                  :max="65535"
                  :show-button="false"
                  placeholder="例如 1080"
                />
              </n-form-item>
            </div>
            <div class="remote-edit-grid remote-edit-grid-2">
              <n-form-item label="代理用户名">
                <n-input v-model:value="form.proxyUsername" placeholder="可选" />
              </n-form-item>
              <n-form-item label="代理密码">
                <n-input
                  v-model:value="form.proxyPassword"
                  type="password"
                  show-password-on="click"
                  :placeholder="editingId ? '留空表示不修改已保存的代理密码' : '可选'"
                />
              </n-form-item>
            </div>
          </template>
        </n-form>
      </div>

      <n-alert v-if="testError" type="error" :bordered="false" class="remote-edit-alert">
        {{ testError }}
      </n-alert>
    </div>
    <template #footer>
      <div class="modal-footer">
        <n-button :disabled="saving" @click="remoteStore.closeEditor()">取消</n-button>
        <n-button :loading="saving" @click="save(false)">保存</n-button>
        <n-button type="primary" :loading="saving" @click="save(true)">保存并测试</n-button>
      </div>
    </template>
  </n-modal>
</template>

<script setup lang="ts">
import { computed, reactive, ref, watch } from 'vue';
import {
  NAlert,
  NButton,
  NDivider,
  NForm,
  NFormItem,
  NInput,
  NInputNumber,
  NModal,
  NSelect,
} from 'naive-ui';
import { useRemoteStore } from '../stores/remote';
import { api, extractError } from '../services/api';
import { message } from '../services/feedback';

const remoteStore = useRemoteStore();
const editingId = ref<string | null>(null);
const saving = ref(false);
const testError = ref('');

const protocolOptions = [
  { label: 'SFTP（SSH 文件传输）', value: 'sftp' },
  { label: 'FTP', value: 'ftp' },
  { label: 'FTPS（FTP over TLS）', value: 'ftps' },
  { label: 'SMB / CIFS', value: 'smb' },
  { label: 'Rsync（仅浏览 / 上传 / 下载）', value: 'rsync' },
];

const proxyOptions = [
  { label: '不使用代理', value: 'none' },
  { label: 'SOCKS5 代理', value: 'socks5' },
  { label: 'HTTP 代理（CONNECT）', value: 'http' },
];

const form = reactive({
  protocol: 'sftp' as string,
  name: '',
  host: '',
  port: null as number | null,
  username: '',
  password: '',
  share: '',
  root: '',
  timeoutSeconds: 15 as number | null,
  proxyType: 'none' as string,
  proxyHost: '',
  proxyPort: null as number | null,
  proxyUsername: '',
  proxyPassword: '',
});

const defaultPort = computed(() => {
  if (form.port && form.port > 0) return form.port;
  return form.protocol === 'sftp' ? 22 : form.protocol === 'smb' ? 445 : form.protocol === 'rsync' ? 873 : 21;
});

const rootPlaceholder = computed(() => {
  if (form.protocol === 'smb' || form.protocol === 'rsync') {
    return '共享/模块内子目录（可留空），例如 /';
  }
  if (form.protocol === 'sftp') {
    return '远程根目录，例如 /home/user/remote-test（留空为 /）';
  }
  return '远程根目录，例如 /（留空为 /）';
});

function resetForm() {
  editingId.value = null;
  testError.value = '';
  form.protocol = 'sftp';
  form.name = '';
  form.host = '';
  form.port = null;
  form.username = '';
  form.password = '';
  form.share = '';
  form.root = '';
  form.timeoutSeconds = 15;
  form.proxyType = 'none';
  form.proxyHost = '';
  form.proxyPort = null;
  form.proxyUsername = '';
  form.proxyPassword = '';
}

function fillForm(c: import('../types').RemoteConnection) {
  editingId.value = c.id;
  testError.value = '';
  form.protocol = c.protocol;
  form.name = c.name;
  form.host = c.host;
  form.port = c.port || null;
  form.username = c.username;
  form.password = '';
  form.share = c.share || '';
  form.root = c.root || '';
  form.timeoutSeconds = c.timeoutSeconds || 15;
  form.proxyType = c.proxyType || 'none';
  form.proxyHost = c.proxyHost || '';
  form.proxyPort = c.proxyPort || null;
  form.proxyUsername = c.proxyUsername || '';
  form.proxyPassword = '';
}

watch(
  () => remoteStore.editVisible,
  (visible) => {
    if (!visible) return;
    if (remoteStore.editorMode === 'edit' && remoteStore.editorSource) {
      fillForm(remoteStore.editorSource);
    } else {
      resetForm();
    }
  }
);

function validate(): string | null {
  if (!form.name.trim()) return '请填写连接名称';
  if (!form.host.trim()) return '请填写主机地址';
  if ((form.protocol === 'smb' || form.protocol === 'rsync') && !form.share.trim()) {
    return form.protocol === 'rsync' ? '请填写 Rsync 模块名' : '请填写 SMB 共享名';
  }
  if (form.proxyType !== 'none') {
    if (!form.proxyHost.trim() || !form.proxyPort) return '请填写代理主机和端口';
  }
  return null;
}

async function save(andTest: boolean) {
  if (saving.value) return;
  const err = validate();
  if (err) {
    testError.value = err;
    return;
  }
  saving.value = true;
  testError.value = '';
  try {
    const saved = await remoteStore.save({
      id: editingId.value || undefined,
      name: form.name.trim(),
      protocol: form.protocol,
      host: form.host.trim(),
      port: form.port || undefined,
      username: form.username.trim(),
      password: form.password ? form.password : undefined,
      share: form.share.trim(),
      root: form.root.trim(),
      timeoutSeconds: form.timeoutSeconds || 15,
      proxyType: form.proxyType,
      proxyHost: form.proxyHost.trim(),
      proxyPort: form.proxyPort || 0,
      proxyUsername: form.proxyUsername.trim(),
      proxyPassword: form.proxyPassword ? form.proxyPassword : undefined,
    });
    editingId.value = saved.id;
    form.password = '';
    form.proxyPassword = '';
    if (andTest) {
      try {
        const result = await api.remoteTestConnection(saved.id);
        message.success(`连接成功：${saved.name}（${result}）`);
        remoteStore.closeEditor(true);
      } catch (e) {
        testError.value = `连接失败：${extractError(e)}`;
      }
    } else {
      message.success('已保存远程连接');
      remoteStore.closeEditor(true);
    }
  } catch (e) {
    testError.value = extractError(e);
  } finally {
    saving.value = false;
  }
}
</script>
