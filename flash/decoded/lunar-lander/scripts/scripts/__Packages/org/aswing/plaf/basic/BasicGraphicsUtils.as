class org.aswing.plaf.basic.BasicGraphicsUtils
{
   function BasicGraphicsUtils()
   {
   }
   static function drawUpperedBezel(g, r, shadow, darkShadow, highlight, lightHighlight)
   {
      var _loc3_ = r.x;
      var _loc2_ = r.y;
      var _loc5_ = r.width;
      var _loc4_ = r.height;
      var _loc1_ = new org.aswing.graphics.SolidBrush(darkShadow,100);
      g.fillRectangleRingWithThickness(_loc1_,_loc3_,_loc2_,_loc5_,_loc4_,1);
      _loc1_.setASColor(lightHighlight);
      g.fillRectangleRingWithThickness(_loc1_,_loc3_,_loc2_,_loc5_ - 1,_loc4_ - 1,1);
      _loc1_.setASColor(highlight);
      g.fillRectangleRingWithThickness(_loc1_,_loc3_ + 1,_loc2_ + 1,_loc5_ - 2,_loc4_ - 2,1);
      _loc1_.setASColor(shadow);
      g.fillRectangle(_loc1_,_loc3_ + _loc5_ - 2,_loc2_ + 1,1,_loc4_ - 2);
      g.fillRectangle(_loc1_,_loc3_ + 1,_loc2_ + _loc4_ - 2,_loc5_ - 2,1);
   }
   static function drawLoweredBezel(g, r, shadow, darkShadow, highlight, lightHighlight)
   {
      var _loc3_ = r.x;
      var _loc2_ = r.y;
      var _loc5_ = r.width;
      var _loc4_ = r.height;
      var _loc1_ = new org.aswing.graphics.SolidBrush(darkShadow,100);
      g.fillRectangleRingWithThickness(_loc1_,_loc3_,_loc2_,_loc5_,_loc4_,1);
      _loc1_.setASColor(darkShadow);
      g.fillRectangleRingWithThickness(_loc1_,_loc3_,_loc2_,_loc5_ - 1,_loc4_ - 1,1);
      _loc1_.setASColor(highlight);
      g.fillRectangleRingWithThickness(_loc1_,_loc3_ + 1,_loc2_ + 1,_loc5_ - 2,_loc4_ - 2,1);
      _loc1_.setASColor(highlight);
      g.fillRectangle(_loc1_,_loc3_ + _loc5_ - 2,_loc2_ + 1,1,_loc4_ - 2);
      g.fillRectangle(_loc1_,_loc3_ + 1,_loc2_ + _loc4_ - 2,_loc5_ - 2,1);
   }
   static function drawBezel(g, r, isPressed, shadow, darkShadow, highlight, lightHighlight)
   {
      if(isPressed)
      {
         drawLoweredBezel(g,r,shadow,darkShadow,highlight,lightHighlight);
      }
      else
      {
         drawUpperedBezel(g,r,shadow,darkShadow,highlight,lightHighlight);
      }
   }
   static function paintBezel(g, r, isPressed, shadow, darkShadow, highlight, lightHighlight)
   {
      if(isPressed)
      {
         paintLoweredBevel(g,r,shadow,darkShadow,highlight,lightHighlight);
      }
      else
      {
         paintRaisedBevel(g,r,shadow,darkShadow,highlight,lightHighlight);
      }
   }
   static function paintRaisedBevel(g, r, shadow, darkShadow, highlight, lightHighlight)
   {
      var _loc4_ = r.height - 1;
      var _loc5_ = r.width - 1;
      var _loc2_ = r.x + 0.5;
      var _loc1_ = r.y + 0.5;
      var _loc3_ = new org.aswing.graphics.AdvancedPen(lightHighlight,1,undefined,"normal","square","miter");
      g.drawLine(_loc3_,_loc2_,_loc1_,_loc2_,_loc1_ + _loc4_ - 2);
      g.drawLine(_loc3_,_loc2_ + 1,_loc1_,_loc2_ + _loc5_ - 2,_loc1_);
      _loc3_.setASColor(highlight);
      g.drawLine(_loc3_,_loc2_ + 1,_loc1_ + 1,_loc2_ + 1,_loc1_ + _loc4_ - 3);
      g.drawLine(_loc3_,_loc2_ + 2,_loc1_ + 1,_loc2_ + _loc5_ - 3,_loc1_ + 1);
      _loc3_.setASColor(darkShadow);
      g.drawLine(_loc3_,_loc2_,_loc1_ + _loc4_ - 1,_loc2_ + _loc5_ - 1,_loc1_ + _loc4_ - 1);
      g.drawLine(_loc3_,_loc2_ + _loc5_ - 1,_loc1_,_loc2_ + _loc5_ - 1,_loc1_ + _loc4_ - 2);
      _loc3_.setASColor(shadow);
      g.drawLine(_loc3_,_loc2_ + 1,_loc1_ + _loc4_ - 2,_loc2_ + _loc5_ - 2,_loc1_ + _loc4_ - 2);
      g.drawLine(_loc3_,_loc2_ + _loc5_ - 2,_loc1_ + 1,_loc2_ + _loc5_ - 2,_loc1_ + _loc4_ - 3);
   }
   static function paintLoweredBevel(g, r, shadow, darkShadow, highlight, lightHighlight)
   {
      var _loc4_ = r.height - 1;
      var _loc5_ = r.width - 1;
      var _loc2_ = r.x + 0.5;
      var _loc1_ = r.y + 0.5;
      var _loc3_ = new org.aswing.graphics.AdvancedPen(shadow,1,undefined,"normal","square","miter");
      g.drawLine(_loc3_,_loc2_,_loc1_,_loc2_,_loc1_ + _loc4_ - 1);
      g.drawLine(_loc3_,_loc2_ + 1,_loc1_,_loc2_ + _loc5_ - 1,_loc1_);
      _loc3_.setASColor(darkShadow);
      g.drawLine(_loc3_,_loc2_ + 1,_loc1_ + 1,_loc2_ + 1,_loc1_ + _loc4_ - 2);
      g.drawLine(_loc3_,_loc2_ + 2,_loc1_ + 1,_loc2_ + _loc5_ - 2,_loc1_ + 1);
      _loc3_.setASColor(lightHighlight);
      g.drawLine(_loc3_,_loc2_ + 1,_loc1_ + _loc4_ - 1,_loc2_ + _loc5_ - 1,_loc1_ + _loc4_ - 1);
      g.drawLine(_loc3_,_loc2_ + _loc5_ - 1,_loc1_ + 1,_loc2_ + _loc5_ - 1,_loc1_ + _loc4_ - 2);
      _loc3_.setASColor(highlight);
      g.drawLine(_loc3_,_loc2_ + 2,_loc1_ + _loc4_ - 2,_loc2_ + _loc5_ - 2,_loc1_ + _loc4_ - 2);
      g.drawLine(_loc3_,_loc2_ + _loc5_ - 2,_loc1_ + 2,_loc2_ + _loc5_ - 2,_loc1_ + _loc4_ - 3);
   }
}
