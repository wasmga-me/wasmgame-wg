class org.aswing.plaf.basic.border.FrameBorder implements org.aswing.plaf.UIResource, org.aswing.border.Border
{
   var activeColor;
   var inactiveColor;
   static var BAR = 2;
   function FrameBorder()
   {
      this.activeColor = org.aswing.UIManager.getColor("Frame.activeCaptionBorder");
      this.inactiveColor = org.aswing.UIManager.getColor("Frame.inactiveCaptionBorder");
   }
   function paintBorder(c, g, bounds)
   {
      var _loc5_ = org.aswing.JFrame(c);
      var _loc4_ = !_loc5_.isActive() ? this.inactiveColor : this.activeColor;
      g.beginFill(new org.aswing.graphics.SolidBrush(new org.aswing.ASColor(_loc4_.getRGB(),40)));
      g.roundRect(bounds.x,bounds.y + BAR,bounds.width,bounds.height - BAR,4,4,0,0);
      g.rectangle(bounds.x + BAR,bounds.y + BAR + 1,bounds.height - BAR * 2,bounds.height - BAR - 2);
      g.endFill();
      g.beginFill(new org.aswing.graphics.SolidBrush(_loc4_));
      g.roundRect(bounds.x + BAR,bounds.y,bounds.width - BAR * 2,bounds.height - BAR,5,5,0,0);
      g.roundRect(bounds.x + BAR + 1,bounds.y + 1,bounds.width - BAR * 2 - 2,bounds.height - BAR - 2,5,5,0,0);
      g.endFill();
      g.beginFill(new org.aswing.graphics.SolidBrush(_loc4_.brighter(0.9)));
      g.roundRect(bounds.x + BAR + 1,bounds.y + 1,bounds.width - BAR * 2 - 2,bounds.height - BAR - 2,5,5,0,0);
      g.roundRect(bounds.x + BAR + 2,bounds.y + 2,bounds.width - BAR * 2 - 4,bounds.height - BAR - 4,4,4,0,0);
      g.endFill();
   }
   function getBorderInsets(c, bounds)
   {
      return new org.aswing.Insets(2,BAR + 2,BAR + 2,BAR + 2);
   }
   function uninstallBorder(c)
   {
   }
}
