import type {
  ConfiguracionSincronizacionPersonalDto,
  ConfigurarSincronizacionPersonalPayload,
  ResultadoSincronizacionPersonalDto,
} from "../tipos/sincronizacionPersonal";
import { invocar } from "./invocar";

export function obtenerConfiguracionSincronizacionPersonal(): Promise<ConfiguracionSincronizacionPersonalDto> {
  return invocar<ConfiguracionSincronizacionPersonalDto>(
    "obtener_configuracion_sincronizacion",
    undefined,
    { registrarDetalleError: false },
  );
}

export function configurarSincronizacionPersonal(payload: ConfigurarSincronizacionPersonalPayload): Promise<void> {
  return invocar<void>("configurar_sincronizacion_multidispositivo", { payload }, { registrarDetalleError: false });
}

export function desactivarSincronizacionPersonal(): Promise<void> {
  return invocar<void>("desactivar_sincronizacion_multidispositivo", undefined, { registrarDetalleError: false });
}

export function sincronizarLibroPersonal(): Promise<ResultadoSincronizacionPersonalDto> {
  return invocar<ResultadoSincronizacionPersonalDto>("sincronizar_dispositivos", undefined, { registrarDetalleError: false });
}
