import { h, ref } from 'vue';
import { NInput } from 'naive-ui';
import { dialog } from '../services/feedback';

export function promptInputText(
  title: string,
  initial: string,
  placeholder: string,
  onOk: (name: string) => void
) {
  const value = ref(initial);
  dialog.create({
    title,
    content: () =>
      h(NInput, {
        value: value.value,
        placeholder,
        autofocus: true,
        'onUpdate:value': (v: string) => {
          value.value = v;
        },
      }),
    positiveText: '确定',
    negativeText: '取消',
    onPositiveClick: () => {
      const name = value.value.trim();
      if (!name) return false;
      onOk(name);
      return true;
    },
  });
}

export function promptGroupName(
  title: string,
  initial: string,
  onOk: (name: string) => void
) {
  promptInputText(title, initial, '分组名称', onOk);
}
