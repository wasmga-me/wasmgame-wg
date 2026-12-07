class org.aswing.plaf.basic.icon.ProgressBarIcon implements org.aswing.plaf.UIResource, org.aswing.Icon
{
   var color;
   var indeterminatePercent;
   function ProgressBarIcon()
   {
      this.indeterminatePercent = 0;
      this.color = org.aswing.UIManager.getColor("ProgressBar.progressColor");
   }
   function getIconWidth()
   {
      return 0;
   }
   function getIconHeight()
   {
      return 0;
   }
   function paintIcon(com, g, x, y)
   {
      var _loc9_ = org.aswing.overflow.JProgressBar(com);
      if(_loc9_ == null)
      {
         return undefined;
      }
      var _loc10_;
      if(_loc9_.isIndeterminate())
      {
         _loc10_ = this.indeterminatePercent;
         this.indeterminatePercent += 0.1;
         if(this.indeterminatePercent > 1)
         {
            this.indeterminatePercent = 0;
         }
      }
      else
      {
         _loc10_ = _loc9_.getPercentComplete();
      }
      var _loc4_ = com.getPaintBounds();
      var _loc2_ = new org.aswing.geom.Rectangle(_loc4_);
      var _loc3_ = 5;
      var _loc6_ = 1;
      g.beginFill(new org.aswing.graphics.SolidBrush(this.color));
      var _loc7_;
      var _loc8_;
      if(_loc9_.getOrientation() == org.aswing.overflow.JProgressBar.VERTICAL)
      {
         _loc2_.height = _loc3_;
         _loc7_ = _loc4_.y + _loc4_.height - _loc4_.height * _loc10_;
         _loc2_.y = _loc4_.y + _loc4_.height - _loc3_;
         while(_loc2_.y >= _loc7_)
         {
            g.rectangle(_loc2_.x,_loc2_.y,_loc2_.width,_loc2_.height);
            _loc2_.y -= _loc3_ + _loc6_;
         }
         if(_loc2_.y < _loc7_ && _loc2_.y + _loc3_ > _loc7_)
         {
            _loc2_.height = _loc3_ - (_loc7_ - _loc2_.y);
            _loc2_.y = _loc7_;
            g.rectangle(_loc2_.x,_loc2_.y,_loc2_.width,_loc2_.height);
         }
      }
      else
      {
         _loc2_.width = _loc3_;
         _loc8_ = _loc4_.x + _loc4_.width * _loc10_;
         while(_loc2_.x <= _loc8_ - _loc3_)
         {
            g.rectangle(_loc2_.x,_loc2_.y,_loc2_.width,_loc2_.height);
            _loc2_.x += _loc3_ + _loc6_;
         }
         _loc2_.width = _loc8_ - _loc2_.x;
         if(_loc2_.width > 0)
         {
            g.rectangle(_loc2_.x,_loc2_.y,_loc2_.width,_loc2_.height);
         }
      }
      g.endFill();
   }
   function uninstallIcon(com)
   {
   }
}
