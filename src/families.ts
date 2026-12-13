// Adapted for NSH Design from nsh-dev-ui. See NOTICE.
const cjk = "'PingFang SC', 'PingFang TC', 'Microsoft YaHei UI', 'Noto Sans CJK SC', 'Noto Sans CJK TC'";
export const faces = { sans: "Inter", mono: "JetBrains Mono" } as const;
export const native = { sans: "system-ui", mono: "monospace" } as const;
export const fonts = {
  sans: `${faces.sans}, ${cjk}, system-ui, sans-serif`,
  mono: `'${faces.mono}', ui-monospace, Menlo, Consolas, ${cjk}, monospace`,
};
export const tracking = -0.12;
