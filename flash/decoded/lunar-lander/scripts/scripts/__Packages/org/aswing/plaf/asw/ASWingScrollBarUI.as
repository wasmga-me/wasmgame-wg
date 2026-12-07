class org.aswing.plaf.asw.ASWingScrollBarUI extends org.aswing.plaf.basic.BasicScrollBarUI
{
   var isVertical;
   var thumbColor;
   var thumbDarkShadowColor;
   var thumbHighlightColor;
   var thumbLightHighlightColor;
   var thumbLightShadowColor;
   function ASWingScrollBarUI()
   {
      super();
   }
   function paintThumb(thumMC, size, isPressed)
   {
      var _loc8_ = size.width;
      var _loc7_ = size.height;
      thumMC.clear();
      var _loc2_ = new org.aswing.graphics.Graphics(thumMC);
      var _loc6_ = new org.aswing.geom.Rectangle(0,0,_loc8_,_loc7_);
      if(isPressed)
      {
         _loc2_.fillRectangle(new org.aswing.graphics.SolidBrush(this.thumbColor),_loc6_.x,_loc6_.y,_loc6_.width,_loc6_.height);
      }
      else
      {
         org.aswing.plaf.asw.ASWingGraphicsUtils.drawControlBackground(_loc2_,_loc6_,this.thumbColor,!this.isVertical() ? 1.5707963267948966 : 0);
      }
      org.aswing.plaf.basic.BasicGraphicsUtils.drawBezel(_loc2_,_loc6_,isPressed,this.thumbLightShadowColor,this.thumbDarkShadowColor,this.thumbHighlightColor,this.thumbLightHighlightColor);
      var _loc3_ = new org.aswing.graphics.Pen(this.thumbDarkShadowColor,0);
      var _loc4_;
      var _loc5_;
      if(this.isVertical())
      {
         _loc4_ = _loc7_ / 2;
         _loc2_.drawLine(_loc3_,4,_loc4_,_loc8_ - 4,_loc4_);
         _loc2_.drawLine(_loc3_,4,_loc4_ + 2,_loc8_ - 4,_loc4_ + 2);
         _loc2_.drawLine(_loc3_,4,_loc4_ - 2,_loc8_ - 4,_loc4_ - 2);
      }
      else
      {
         _loc5_ = _loc8_ / 2;
         _loc2_.drawLine(_loc3_,_loc5_,4,_loc5_,_loc7_ - 4);
         _loc2_.drawLine(_loc3_,_loc5_ + 2,4,_loc5_ + 2,_loc7_ - 4);
         _loc2_.drawLine(_loc3_,_loc5_ - 2,4,_loc5_ - 2,_loc7_ - 4);
      }
   }
}
