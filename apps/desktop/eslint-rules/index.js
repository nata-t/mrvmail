// mrvmail's own lint rules, registered in eslint.config.js as the "mrv" plugin.
import noRawDesignValues from "./no-raw-design-values.js";

export default {
  meta: { name: "eslint-plugin-mrv" },
  rules: {
    "no-raw-design-values": noRawDesignValues,
  },
};
