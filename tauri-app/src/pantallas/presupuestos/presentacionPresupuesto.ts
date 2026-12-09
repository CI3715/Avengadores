import type { EstadoPresupuesto } from "../../tipos/sugerenciasTipos";

const formatoMes = new Intl.DateTimeFormat("es-VE", {
  month: "long",
  year: "numeric",
  timeZone: "UTC",
});

export function mostrarMes(mes: string) {
  return formatoMes.format(new Date(mes + "-01T00:00:00Z"));
}

const formatoMesCorto = new Intl.DateTimeFormat("es-VE", { month: "short", year: "numeric", timeZone: "UTC" });

export function mostrarMesCorto(mes: string) {
  const partes = formatoMesCorto.formatToParts(new Date(`${mes}-01T00:00:00Z`));
  const nombre = partes.find((parte) => parte.type === "month")?.value.replace(/\.$/, "");
  const anio = partes.find((parte) => parte.type === "year")?.value;
  return nombre && anio ? `${nombre[0].toUpperCase()}${nombre.slice(1)} ${anio}` : mes;
}

export function presentarEstadoPresupuesto(estado: EstadoPresupuesto | null) {
  if (estado === "EnOrden") return { etiqueta: "En orden", clase: "en-orden", excedido: null };
  if (estado === "CercaDelLimite") return { etiqueta: "Cerca del límite", clase: "cerca", excedido: null };
  if (estado) return { etiqueta: "Excedido", clase: "excedido", excedido: estado.Excedido.monto_excedido };
  return { etiqueta: "Avance no disponible", clase: "sin-avance", excedido: null };
}

// Solo cambia los separadores y conserva todos los dígitos del decimal de Rust.
export function mostrarMonto(monto: string, moneda: string) {
  const [entero, decimales] = monto.split(".");
  const agrupado = entero.replace(/\B(?=(\d{3})+(?!\d))/g, ".");
  return agrupado + (decimales ? "," + decimales : "") + " " + moneda;
}
