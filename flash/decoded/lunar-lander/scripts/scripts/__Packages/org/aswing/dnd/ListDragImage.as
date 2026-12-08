class org.aswing.dnd.ListDragImage implements org.aswing.dnd.DraggingImage
{
   var height;
   var number;
   var target;
   var textField;
   var width;
   var x;
   var y;
   function ListDragImage(list, offsetY)
   {
      this.height = list.getCellFactory().getCellHeight();
      if(this.height == null)
      {
         this.height = 18;
      }
      this.width = list.getInsets().getInsideSize(list.getSize()).width - 10;
      this.number = list.getSelectedIndices().length;
      this.x = 0;
      this.y = offsetY;
   }
   function setCanvas(target)
   {
      this.target = target;
      this.textField.removeTextField();
      this.textField = org.aswing.ElementCreater.getInstance().createTF(target,"n_of_draging_text");
   }
   function switchToAcceptImage()
   {
      this.target.clear();
      this.drawItems(new org.aswing.graphics.Graphics(this.target),true);
   }
   function switchToRejectImage()
   {
      this.target.clear();
      this.drawItems(new org.aswing.graphics.Graphics(this.target),false);
   }
   function drawItems(g, allow)
   {
      var _loc4_ = this.width;
      var _loc3_ = this.height;
      var _loc2_ = Math.min(_loc4_,_loc3_) - 2;
      if(!allow)
      {
         g.drawLine(new org.aswing.graphics.Pen(org.aswing.ASColor.RED,2),this.x + 1,this.y + 1,this.x + 1 + _loc2_,this.y + 1 + _loc2_);
         g.drawLine(new org.aswing.graphics.Pen(org.aswing.ASColor.RED,2),this.x + 1 + _loc2_,this.y + 1,this.x + 1,this.y + 1 + _loc2_);
      }
      this.textField._visible = false;
      if(this.number > 1)
      {
         if(this.number > 2)
         {
            g.drawRectangle(new org.aswing.graphics.Pen(org.aswing.ASColor.GRAY),this.x + 4,this.y + 4,_loc4_ - 3,_loc3_ - 2);
            this.textField._visible = true;
            this.textField._x = this.x + this.width + 2;
            this.textField._y = this.y;
            this.textField.text = this.number + "";
         }
         g.drawRectangle(new org.aswing.graphics.Pen(org.aswing.ASColor.GRAY),this.x + 2,this.y + 2,_loc4_ - 1,_loc3_ - 1);
      }
      g.drawRectangle(new org.aswing.graphics.Pen(org.aswing.ASColor.GRAY),this.x,this.y,_loc4_,_loc3_);
   }
}
