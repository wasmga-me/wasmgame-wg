class org.aswing.plaf.basic.icon.RadioButtonIcon implements org.aswing.plaf.UIResource, org.aswing.Icon
{
   var darkShadow;
   var highlight;
   var lightHighlight;
   var shadow;
   static var instance;
   function RadioButtonIcon()
   {
      super();
      this.reloadColors();
   }
   static function createInstance()
   {
      if(instance == null)
      {
         instance = new org.aswing.plaf.basic.icon.RadioButtonIcon();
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
      this.shadow = _loc2_.getColor("RadioButton.shadow");
      this.darkShadow = _loc2_.getColor("RadioButton.darkShadow");
      this.highlight = _loc2_.getColor("RadioButton.light");
      this.lightHighlight = _loc2_.getColor("RadioButton.highlight");
   }
   function getIconWidth()
   {
      return 13;
   }
   function getIconHeight()
   {
      return 13;
   }
   function paintIcon(com, g, x, y)
   {
      var _loc6_ = org.aswing.JRadioButton(com);
      var _loc5_ = _loc6_.getModel();
      var _loc15_ = _loc5_.isSelected();
      var _loc7_ = this.darkShadow;
      var _loc20_ = this.highlight;
      var _loc8_ = this.shadow;
      var _loc9_ = _loc6_.getForeground();
      if(!_loc5_.isEnabled())
      {
         _loc7_ = _loc20_ = _loc8_ = _loc6_.getBackground();
         _loc9_ = this.darkShadow;
      }
      else if(_loc5_.isPressed())
      {
         _loc7_ = this.shadow;
         _loc8_ = this.darkShadow;
      }
      var _loc12_ = this.getIconWidth();
      var _loc10_ = this.getIconHeight();
      var _loc17_ = x + _loc12_ / 2;
      var _loc16_ = y + _loc10_ / 2;
      var _loc4_ = _loc12_ / 2;
      var _loc3_ = _loc10_ / 2;
      var _loc2_ = new org.aswing.graphics.SolidBrush(this.darkShadow);
      g.fillEllipse(_loc2_,x,y,_loc12_,_loc10_);
      _loc2_.setASColor(this.highlight);
      g.fillEllipse(_loc2_,x + 1,y + 1,_loc12_ - 2,_loc10_ - 2);
      var _loc19_ = [14474200,16777215];
      var _loc13_ = [100,100];
      var _loc23_ = [0,255];
      var _loc14_ = {matrixType:"box",x:x + 2,y:y + 2,w:_loc12_ - 3,h:_loc10_ - 3,r:0.7853981633974483};
      var _loc18_ = new org.aswing.graphics.GradientBrush(org.aswing.graphics.GradientBrush.LINEAR,_loc19_,_loc13_,_loc23_,_loc14_);
      g.fillEllipse(_loc18_,x + 2,y + 2,_loc12_ - 4,_loc10_ - 4);
      if(_loc15_)
      {
         _loc4_ = _loc12_ / 5;
         _loc3_ = _loc10_ / 5;
         _loc2_ = new org.aswing.graphics.SolidBrush(_loc9_);
         g.fillEllipse(_loc2_,_loc17_ - _loc4_,_loc16_ - _loc3_,_loc4_ * 2,_loc3_ * 2);
      }
   }
   function uninstallIcon(com)
   {
   }
}
