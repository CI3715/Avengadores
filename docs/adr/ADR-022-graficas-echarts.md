# ADR-022 · Gráficas de informes con ECharts

## Contexto

La Entrega 10 muestra patrimonio, gasto por categoría y evolución mensual con los datos del libro local. La aplicación debe dibujar las gráficas sin conexión y permitir leer los valores exactos.

## Decisión

Reutilizar Apache ECharts y declarar su dependencia en el paquete `tauri-app`, que instala CI. Vite incorpora los módulos de barras, línea, ejes, leyenda y Canvas al instalador sin cargar recursos de un CDN.

Los comandos Rust siguen siendo la fuente de los saldos, agregados, conversiones, presupuestos y netos. La conversión temporal a números sirve para dibujar en Canvas. Las tablas muestran los importes del contrato y las tasas faltantes. La línea conserva los huecos de los meses no valorables. Para comparar saldos de cuentas, el selector agrupa por moneda original, ya que el DTO solo proporciona el saldo convertido como texto formateado.

## Consecuencias

El mismo componente gestiona la inicialización, el redimensionamiento y la liberación de las gráficas. Las tablas permiten usar los informes con teclado o táctil y conservan los valores decimales. Los avisos de licencia se incluyen en `THIRD-PARTY-NOTICES`.
