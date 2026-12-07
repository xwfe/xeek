import { open } from "nsh/test";

type OpenOptions = Parameters<typeof open>[1];
type App = Awaited<ReturnType<typeof open>>;

function unsupported(error: unknown) {
  return (error as { code?: string }).code === "ERR_NSH_TEST_UNSUPPORTED";
}

// 设备目标不接受视口/平台选项，退回设备全屏。
export async function openApp(path: string, options?: OpenOptions): Promise<App> {
  if (!options) return open(path);
  try {
    return await open(path, options);
  } catch (error) {
    if (!unsupported(error)) throw error;
    return open(path);
  }
}

// 只在目标能接受指定视口/平台时运行；否则跳过该用例。
export async function openSized(path: string, options: OpenOptions): Promise<App | null> {
  try {
    return await open(path, options);
  } catch (error) {
    if (unsupported(error)) return null;
    throw error;
  }
}
