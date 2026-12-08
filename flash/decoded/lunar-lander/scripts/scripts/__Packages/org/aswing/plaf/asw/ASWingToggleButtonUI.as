class org.aswing.plaf.asw.ASWingToggleButtonUI extends org.aswing.plaf.basic.BasicToggleButtonUI
{
   static var asWingToggleButtonUI;
   function ASWingToggleButtonUI()
   {
      super();
   }
   static function createInstance(c)
   {
      if(asWingToggleButtonUI == null)
      {
         asWingToggleButtonUI = new org.aswing.plaf.asw.ASWingToggleButtonUI();
      }
      return asWingToggleButtonUI;
   }
   function paintBackGround(com, g, b)
   {
      var _loc1_;
      if(com.isOpaque())
      {
         _loc1_ = org.aswing.AbstractButton(com);
         if(_loc1_.getModel().isSelected() || _loc1_.getModel().isPressed())
         {
            g.fillRectangle(new org.aswing.graphics.SolidBrush(com.getBackground().darker(0.9)),b.x,b.y,b.width,b.height);
         }
         else
         {
            org.aswing.plaf.asw.ASWingButtonUI.paintASWingLAFButtonBackGround(_loc1_,g,b);
         }
      }
   }
}
