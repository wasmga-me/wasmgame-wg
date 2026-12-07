class org.aswing.plaf.asw.border.FrameBorder implements org.aswing.plaf.UIResource, org.aswing.border.Border
{
   var activeColor;
   var inactiveColor;
   static var GLASS = 4;
   function FrameBorder()
   {
      this.activeColor = org.aswing.UIManager.getColor("Frame.activeCaptionBorder");
      this.inactiveColor = org.aswing.UIManager.getColor("Frame.inactiveCaptionBorder");
   }
   function paintBorder(c, g, b)
   {
      var _loc5_ = org.aswing.JFrame(c);
      var _loc3_ = !_loc5_.isActive() ? this.inactiveColor : this.activeColor;
      g.drawRoundRect(new org.aswing.graphics.Pen(_loc3_,1),b.x + 0.5,b.y + 0.5,b.width - 1,b.height - 1,GLASS + 4);
      g.drawRoundRect(new org.aswing.graphics.Pen(org.aswing.ASColor.WHITE,1),b.x + 1.5,b.y + 1.5,b.width - 3,b.height - 3,GLASS + 3);
      g.fillRoundRectRingWithThickness(new org.aswing.graphics.SolidBrush(_loc3_.getRGB(),20),b.x + 2,b.y + 2,b.width - 4,b.height - 4,GLASS + 2,GLASS,GLASS + 1);
      g.drawRoundRect(new org.aswing.graphics.Pen(_loc3_,1),b.x + 2.5 + GLASS,b.y + 2.5 + GLASS,b.width - 5 - GLASS * 2,b.height - 5 - GLASS * 2,GLASS,GLASS,0,0);
   }
   function getBorderInsets(c, bounds)
   {
      var _loc1_ = GLASS + 3;
      return new org.aswing.Insets(_loc1_,_loc1_,_loc1_,_loc1_);
   }
   function uninstallBorder(c)
   {
   }
}
