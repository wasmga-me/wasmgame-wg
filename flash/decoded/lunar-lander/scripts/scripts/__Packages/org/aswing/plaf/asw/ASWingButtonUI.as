class org.aswing.plaf.asw.ASWingButtonUI extends org.aswing.plaf.basic.BasicButtonUI
{
   static var asWingButtonUI;
   function ASWingButtonUI()
   {
      super();
   }
   static function createInstance(c)
   {
      if(asWingButtonUI == null)
      {
         asWingButtonUI = new org.aswing.plaf.asw.ASWingButtonUI();
      }
      return asWingButtonUI;
   }
   function paintBackGround(com, g, b)
   {
      var _loc1_ = org.aswing.AbstractButton(com);
      paintASWingLAFButtonBackGround(_loc1_,g,b);
   }
   static function paintASWingLAFButtonBackGround(c, g, b)
   {
      var _loc3_ = c.getBackground() != null ? c.getBackground() : org.aswing.ASColor.WHITE;
      if(c.isOpaque())
      {
         if(c.getModel().isPressed() || c.getModel().isSelected())
         {
            g.fillRectangle(new org.aswing.graphics.SolidBrush(_loc3_),b.x,b.y,b.width,b.height);
            return undefined;
         }
         org.aswing.plaf.asw.ASWingGraphicsUtils.drawControlBackground(g,b,_loc3_,1.5707963267948966);
      }
   }
}
