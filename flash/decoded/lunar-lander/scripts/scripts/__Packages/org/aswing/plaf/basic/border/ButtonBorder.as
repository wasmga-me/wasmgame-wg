class org.aswing.plaf.basic.border.ButtonBorder implements org.aswing.plaf.UIResource, org.aswing.border.Border
{
   var darkShadow;
   var highlight;
   var lightHighlight;
   var shadow;
   static var instance;
   function ButtonBorder()
   {
      super();
      this.reloadColors();
   }
   static function createInstance()
   {
      if(instance == null)
      {
         instance = new org.aswing.plaf.basic.border.ButtonBorder();
      }
      else
      {
         instance.reloadColors();
      }
      return instance;
   }
   function reloadColors()
   {
      var _loc2_ = org.aswing.UIManager.getLookAndFeelDefaults();
      this.shadow = _loc2_.getColor("Button.shadow");
      this.darkShadow = _loc2_.getColor("Button.darkShadow");
      this.highlight = _loc2_.getColor("Button.light");
      this.lightHighlight = _loc2_.getColor("Button.highlight");
   }
   function paintBorder(c, g, bounds)
   {
      var _loc3_ = false;
      var _loc2_;
      if(c instanceof org.aswing.AbstractButton)
      {
         _loc2_ = org.aswing.AbstractButton(c).getModel();
         _loc3_ = _loc2_.isPressed() || _loc2_.isSelected();
      }
      org.aswing.plaf.basic.BasicGraphicsUtils.drawBezel(g,bounds,_loc3_,this.shadow,this.darkShadow,this.highlight,this.lightHighlight);
   }
   function getBorderInsets(c, bounds)
   {
      return new org.aswing.Insets(2,2,2,2);
   }
   function uninstallBorder(c)
   {
   }
}
