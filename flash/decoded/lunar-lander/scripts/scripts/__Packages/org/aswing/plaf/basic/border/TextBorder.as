class org.aswing.plaf.basic.border.TextBorder implements org.aswing.plaf.UIResource, org.aswing.border.Border
{
   var darkShadow;
   var highlight;
   var lightHighlight;
   var shadow;
   function TextBorder(shadow, darkShadow, light, highlight)
   {
      var _loc2_ = org.aswing.UIManager.getLookAndFeelDefaults();
      this.shadow = shadow;
      this.darkShadow = darkShadow;
      this.highlight = highlight;
      this.lightHighlight = light;
   }
   function paintBorder(c, g, r)
   {
      var _loc3_ = r.x;
      var _loc2_ = r.y;
      var _loc6_ = r.width;
      var _loc5_ = r.height;
      var _loc7_ = org.aswing.JTextComponent(c);
      if(_loc7_.isEditable() && _loc7_.isEnabled())
      {
         g.drawRectangle(new org.aswing.graphics.Pen(this.highlight,1),_loc3_ + 0.5,_loc2_ + 0.5,_loc6_ - 1,_loc5_ - 1);
      }
      g.drawRectangle(new org.aswing.graphics.Pen(this.lightHighlight,1),_loc3_ + 1.5,_loc2_ + 1.5,_loc6_ - 3,_loc5_ - 3);
   }
   function getBorderInsets(c, bounds)
   {
      return new org.aswing.Insets(2,2,2,2);
   }
   function uninstallBorder(c)
   {
   }
}
