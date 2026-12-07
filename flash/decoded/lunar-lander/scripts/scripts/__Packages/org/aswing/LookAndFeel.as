class org.aswing.LookAndFeel
{
   function LookAndFeel()
   {
   }
   function getDefaults()
   {
      return null;
   }
   static function installBasicProperties(c, componentUIPrefix)
   {
      c.setUIProperty("opaque",org.aswing.UIManager["get"](componentUIPrefix + "opaque"));
      c.setUIProperty("focusable",org.aswing.UIManager["get"](componentUIPrefix + "focusable"));
   }
   static function installColors(c, defaultBgName, defaultFgName)
   {
      var _loc3_ = c.getBackground();
      if(_loc3_ === undefined || _loc3_ instanceof org.aswing.plaf.UIResource)
      {
         c.setBackground(org.aswing.UIManager.getColor(defaultBgName));
      }
      var _loc2_ = c.getForeground();
      if(_loc2_ === undefined || _loc2_ instanceof org.aswing.plaf.UIResource)
      {
         c.setForeground(org.aswing.UIManager.getColor(defaultFgName));
      }
   }
   static function installFont(c, defaultFontName)
   {
      var _loc1_ = c.getFont();
      if(_loc1_ === undefined || _loc1_ instanceof org.aswing.plaf.UIResource)
      {
         c.setFont(org.aswing.UIManager.getFont(defaultFontName));
      }
   }
   static function installColorsAndFont(c, defaultBgName, defaultFgName, defaultFontName)
   {
      installColors(c,defaultBgName,defaultFgName);
      installFont(c,defaultFontName);
   }
   static function installBorder(c, defaultBorderName)
   {
      var _loc1_ = c.getBorder();
      if(_loc1_ === undefined || _loc1_ instanceof org.aswing.plaf.UIResource)
      {
         c.setBorder(org.aswing.UIManager.getBorder(defaultBorderName));
      }
   }
   static function uninstallBorder(c)
   {
      if(c.getBorder() instanceof org.aswing.plaf.UIResource)
      {
         c.setBorder(undefined);
      }
   }
}
