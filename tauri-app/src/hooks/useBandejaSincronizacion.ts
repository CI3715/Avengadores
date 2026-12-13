// useBandejaSincronizacion.ts — Hook de la pantalla "Sincronización" (Entrega 7, RF-COM-10, RNF-17).
// Carga lo que está guardado en este dispositivo: las partes pendientes de aplicar y los gastos de grupo en cola
// (pendientes de envío y rechazados). Con sesión, también carga tus grupos con la cuenta elegida para cada uno
// y las cuentas que sirven para cada grupo (activas y de su misma moneda; ese filtro lo hace Rust).
// Expone elegir la cuenta de un grupo y descartar un gasto rechazado.
// Se recarga sola cuando la sincronización trae cambios o cuando eliges una cuenta.
import { useCallback, useLayoutEffect, useState } from "react";
import { listarGrupos } from "../servicios/gruposServicio";
import {
  asociarCuentaGrupo,
  cuentasParaGrupo,
  descartarGastoFallido,
  listarColaOffline,
  listarPartesPendientes,
  obtenerCuentaGrupo,
} from "../servicios/sincronizacionServicio";
import { useSesion } from "./useSesion";
import { useAlCambiarLibro } from "./useCambiosLibro";
import { useSincronizacion } from "./useSincronizacion";
import { useUltimaConsulta } from "./useUltimaConsulta";
import type { CuentaDto } from "../tipos/cuenta";
import type { GrupoDto } from "../tipos/grupo";
import type { GastoEnColaDto, PartePendienteDto } from "../tipos/sincronizacion";
import type { ErrorApp } from "../tipos/errores";

// Un grupo con la cuenta elegida en este dispositivo y las cuentas que se pueden elegir
export interface GrupoVinculado {
  grupo: GrupoDto;
  cuentaId: string | null; // null si todavía no se eligió
  cuentas: CuentaDto[];    // vacía si no tienes cuentas en la moneda del grupo
}

// verLocal: hay que mostrar lo guardado en el dispositivo. verGrupos: hay sesión activa para pedir los grupos.
export function useBandejaSincronizacion(verLocal: boolean, verGrupos: boolean) {
  const { usuario, marcarSesionVencida } = useSesion();
  const { avisarCambioLocal, refrescarEstado } = useSincronizacion();
  const usuarioActual = usuario?.nombre_de_usuario ?? "";
  const iniciarConsultaLocal = useUltimaConsulta(verLocal && usuarioActual);
  const iniciarConsultaGrupos = useUltimaConsulta(verGrupos && usuarioActual);

  const [partes, setPartes] = useState<PartePendienteDto[] | null>(null);
  const [cola, setCola] = useState<GastoEnColaDto[] | null>(null);
  const [errorLocal, setErrorLocal] = useState<ErrorApp | null>(null);

  const [vinculos, setVinculos] = useState<GrupoVinculado[] | null>(null);
  const [errorGrupos, setErrorGrupos] = useState<ErrorApp | null>(null);

  // Partes pendientes y cola: solo se leen del dispositivo, no hace falta conexión
  const recargarLocal = useCallback(async () => {
    const esUltima = iniciarConsultaLocal();
    if (!esUltima()) return;
    setErrorLocal(null);
    try {
      const [nuevasPartes, nuevaCola] = await Promise.all([listarPartesPendientes(), listarColaOffline()]);
      if (!esUltima()) return;
      setPartes(nuevasPartes);
      setCola(nuevaCola);
    } catch (e) {
      if (esUltima()) setErrorLocal(e as ErrorApp);
    }
  }, [iniciarConsultaLocal]);

  // Grupos (del servidor) con su cuenta elegida y las cuentas que sirven (del dispositivo)
  const recargarGrupos = useCallback(async () => {
    const esUltima = iniciarConsultaGrupos();
    if (!esUltima()) return;
    setErrorGrupos(null);
    try {
      const { grupos } = await listarGrupos();
      if (!esUltima()) return;
      // Una sola consulta de cuentas por moneda, aunque varios grupos usen la misma
      const monedas = [...new Set(grupos.map((g) => g.moneda))];
      const cuentasPorMoneda = new Map(
        await Promise.all(monedas.map(async (moneda) => [moneda, await cuentasParaGrupo(moneda)] as const)),
      );
      if (!esUltima()) return;
      const elegidas = await Promise.all(grupos.map((g) => obtenerCuentaGrupo(g.id)));
      if (!esUltima()) return;
      setVinculos(
        grupos.map((grupo, i) => ({
          grupo,
          cuentaId: elegidas[i],
          cuentas: cuentasPorMoneda.get(grupo.moneda) ?? [],
        })),
      );
    } catch (e) {
      if (!esUltima()) return;
      const error = e as ErrorApp;
      if (error.campo === "sesion") marcarSesionVencida();
      setErrorGrupos(error);
    }
  }, [iniciarConsultaGrupos, marcarSesionVencida]);

  useLayoutEffect(() => {
    setPartes(null);
    setCola(null);
    if (verLocal) {
      recargarLocal();
    } else {
      setErrorLocal(null);
    }
  }, [verLocal, recargarLocal]);

  useLayoutEffect(() => {
    setVinculos(null);
    if (verGrupos) {
      recargarGrupos();
    } else {
      setErrorGrupos(null);
    }
  }, [verGrupos, recargarGrupos]);

  // Vuelve a cargar todo lo que se está mostrando
  const recargar = useCallback(() => {
    if (verLocal) recargarLocal();
    if (verGrupos) recargarGrupos();
  }, [verLocal, verGrupos, recargarLocal, recargarGrupos]);

  // Si la sincronización trajo partes o envió la cola, la bandeja cambió
  useAlCambiarLibro(recargar, "compartido");

  // Elige o cambia la cuenta del grupo. Devuelve cuántas partes pendientes se aplicaron en ese momento.
  // Lanza ErrorApp si Rust no acepta la cuenta (por ejemplo, de otra moneda).
  const asociar = useCallback(
    async (grupoId: string, cuentaId: string): Promise<number> => {
      const aplicadas = await asociarCuentaGrupo(grupoId, cuentaId);
      if (aplicadas > 0) {
        // Llegaron movimientos al libro: se recargan Mis cuentas, el detalle, Patrimonio y esta bandeja
        avisarCambioLocal();
      } else {
        await recargarGrupos();
      }
      await refrescarEstado();
      return aplicadas;
    },
    [avisarCambioLocal, recargarGrupos, refrescarEstado],
  );

  // Quita de la lista un gasto rechazado (no toca gastos aceptados ni el libro)
  const descartar = useCallback(
    async (id: string) => {
      await descartarGastoFallido(id);
      await recargarLocal();
      await refrescarEstado();
    },
    [recargarLocal, refrescarEstado],
  );

  return { partes, cola, errorLocal, vinculos, errorGrupos, recargar, asociar, descartar };
}
