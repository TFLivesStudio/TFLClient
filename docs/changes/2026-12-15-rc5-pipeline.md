# RC5 — simplificación de la publicación

RC4 aprobó los cinco trabajos de calidad y generó paquetes Linux firmados y el instalador Windows. La comprobación Linux terminó sin indicar la condición exacta y el segundo runner macOS fue cancelado sin logs.

- El mismo conjunto de aceptación nativa macOS se ejecuta ahora en el job de empaquetado de la RC, en lugar de pedir dos runners separados. El CI ordinario conserva sus trabajos completos. Los resultados nativos siguen bloqueando la publicación.
- Se guardan los paquetes firmados como artifacts antes de sus pruebas de instalación para poder diagnosticar problemas sin perder los binarios. El coordinador continúa dependiendo del éxito de la matriz completa.
- Linux informa archivos, versiones, arquitectura, dependencias y la condición exacta de fallo; admite la representación equivalente de prerelease y la dependencia de indicador legacy. Se mantienen instalación DEB, extracción RPM, apertura/cierre AppImage y prueba del actualizador.
- Se preservan los tags anteriores, la firma del actualizador, el manifiesto completo y el canal estable. No se declara la RC lista hasta que Actions la publique.
