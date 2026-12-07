class org.aswing.plaf.basic.icon.CheckBoxIcon implements org.aswing.plaf.UIResource, org.aswing.Icon
{
   var darkShadow;
   var highlight;
   var lightHighlight;
   var shadow;
   static var instance;
   function CheckBoxIcon()
   {
      super();
      this.reloadColors();
   }
   static function createInstance()
   {
      if(instance == null)
      {
         instance = new org.aswing.plaf.basic.icon.CheckBoxIcon();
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
      this.shadow = _loc2_.getColor("CheckBox.shadow");
      this.darkShadow = _loc2_.getColor("CheckBox.darkShadow");
      this.highlight = _loc2_.getColor("CheckBox.light");
      this.lightHighlight = _loc2_.getColor("CheckBox.highlight");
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
      var _loc8_ = org.aswing.JCheckBox(com);
      var _loc7_ = _loc8_.getModel();
      var _loc16_ = _loc7_.isSelected();
      var _loc10_ = this.darkShadow;
      var _loc19_ = this.darkShadow;
      var _loc12_ = this.shadow;
      var _loc13_ = _loc8_.getForeground();
      if(!_loc7_.isEnabled())
      {
         _loc10_ = _loc19_ = _loc12_ = _loc8_.getBackground();
         _loc13_ = this.darkShadow;
      }
      else if(_loc7_.isPressed())
      {
         _loc10_ = this.shadow;
         _loc12_ = this.darkShadow;
      }
      var _loc2_ = this.getIconWidth();
      var _loc5_ = this.getIconHeight();
      var _loc4_ = x + _loc2_ / 2;
      var _loc3_ = y + _loc5_ / 2;
      var _loc26_ = _loc2_ / 2;
      var _loc24_ = _loc5_ / 2;
      var _loc6_ = new org.aswing.graphics.SolidBrush(this.darkShadow);
      g.fillRectangle(_loc6_,x,y,_loc2_,_loc5_);
      _loc6_.setASColor(this.highlight);
      g.fillRectangle(_loc6_,x + 1,y + 1,_loc2_ - 2,_loc5_ - 2);
      var _loc18_ = [14474200,16777215];
      var _loc14_ = [100,100];
      var _loc22_ = [0,255];
      var _loc15_ = {matrixType:"box",x:x + 2,y:y + 2,w:_loc2_ - 3,h:_loc5_ - 3,r:0.7853981633974483};
      var _loc17_ = new org.aswing.graphics.GradientBrush(org.aswing.graphics.GradientBrush.LINEAR,_loc18_,_loc14_,_loc22_,_loc15_);
      g.fillRectangle(_loc17_,x + 2,y + 2,_loc2_ - 4,_loc5_ - 4);
      var _loc11_;
      if(_loc16_)
      {
         _loc11_ = new org.aswing.graphics.Pen(_loc13_,2);
         g.drawLine(_loc11_,_loc4_ - _loc2_ / 2 + 3,_loc3_,_loc4_ - _loc2_ / 2 / 3,_loc3_ + _loc5_ / 2 - 3);
         g.drawLine(_loc11_,_loc4_ - _loc2_ / 2 / 3,_loc3_ + _loc5_ / 2 - 1,_loc4_ + _loc2_ / 2,_loc3_ - _loc5_ / 2 + 1);
      }
   }
   function uninstallIcon(com)
   {
   }
}
