import { invoke } from '@tauri-apps/api/core';

export async function readSheets(filePath: string) {
  return await invoke<string[]>('read_excel_sheets', { filePath });
}

export async function mergeExcels(params: {
  files: string[];
  sheet: string;
  joinColumn: string;
}) {
  return await invoke<string>('merge_excels', params);
}
