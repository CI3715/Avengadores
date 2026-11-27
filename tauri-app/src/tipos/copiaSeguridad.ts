// Contratos de los comandos de Tauri para exportar e importar una copia del libro personal.
export interface CopiaSeguridadPayload {
  ruta_archivo: string;
  frase_paso?: string | null;
}

export interface InspeccionCopiaSeguridadDto {
  cifrada: boolean;
}

export interface ResumenImportacionDto {
  nuevos: number;
  repetidos: number;
  rechazados: number;
  motivo_rechazos: string[];
}
