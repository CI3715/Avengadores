const formatoMes = new Intl.DateTimeFormat("es-VE", {
  month: "long",
  year: "numeric",
  timeZone: "UTC",
});

export function mostrarMes(mes: string) {
  return formatoMes.format(new Date(mes + "-01T00:00:00Z"));
}

// Solo cambia los separadores y conserva todos los dígitos del decimal de Rust.
export function mostrarMonto(monto: string, moneda: string) {
  const [entero, decimales] = monto.split(".");
  const agrupado = entero.replace(/\B(?=(\d{3})+(?!\d))/g, ".");
  return agrupado + (decimales ? "," + decimales : "") + " " + moneda;
}
