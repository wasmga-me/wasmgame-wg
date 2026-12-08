class org.aswing.overflow.JViewport extends org.aswing.Container implements org.aswing.Viewportable
{
   var addEventListener;
   var fireStateChanged;
   var getInsets;
   var getSize;
   var horizontalAlignment;
   var horizontalBlockIncrement;
   var horizontalUnitIncrement;
   var removeAll;
   var revalidate;
   var setName;
   var setSize;
   var tracksHeight;
   var tracksWidth;
   var verticalAlignment;
   var verticalBlockIncrement;
   var verticalUnitIncrement;
   var view;
   static var ON_STATE_CHANGED = "onStateChanged";
   static var CENTER = org.aswing.ASWingConstants.CENTER;
   static var TOP = org.aswing.ASWingConstants.TOP;
   static var LEFT = org.aswing.ASWingConstants.LEFT;
   static var BOTTOM = org.aswing.ASWingConstants.BOTTOM;
   static var RIGHT = org.aswing.ASWingConstants.RIGHT;
   function JViewport(view, tracksWidth, tracksHeight)
   {
      super();
      this.setName("JViewport");
      this.tracksWidth = tracksWidth != undefined ? tracksWidth : false;
      this.tracksHeight = tracksHeight != undefined ? tracksHeight : false;
      this.verticalAlignment = CENTER;
      this.horizontalAlignment = CENTER;
      if(view != undefined)
      {
         this.setView(view);
      }
      this.setLayout(new org.aswing.overflow.ViewportLayout());
      this.updateUI();
   }
   function updateUI()
   {
      this.setUI(org.aswing.plaf.ViewportUI(org.aswing.UIManager.getUI(this)));
   }
   function setUI(newUI)
   {
      super.setUI(newUI);
   }
   function getUIClassID()
   {
      return "ViewportUI";
   }
   function getDefaultBasicUIClass()
   {
      return org.aswing.plaf.basic.BasicViewportUI;
   }
   function setLayout(layout)
   {
      if(!(layout instanceof org.aswing.overflow.ViewportLayout))
      {
         trace(this + " Only on set ViewportLayout to JViewport");
         throw new Error(this + " Only on set ViewportLayout to JViewport");
      }
      super.setLayout(layout);
   }
   function setTracksWidth(b)
   {
      if(b != this.tracksWidth)
      {
         this.tracksWidth = b;
         this.revalidate();
      }
   }
   function isTracksWidth()
   {
      var _loc2_ = this.view;
      if(_loc2_.isTracksViewportWidth != undefined)
      {
         return _loc2_.isTracksViewportWidth();
      }
      return this.tracksWidth;
   }
   function setTracksHeight(b)
   {
      if(this.tracksHeight != b)
      {
         this.tracksHeight = b;
         this.revalidate();
      }
   }
   function isTracksHeight()
   {
      var _loc2_ = this.view;
      if(_loc2_.isTracksViewportHeight != undefined)
      {
         return _loc2_.isTracksViewportHeight();
      }
      return this.tracksHeight;
   }
   function getVerticalAlignment()
   {
      return this.verticalAlignment;
   }
   function setVerticalAlignment(alignment)
   {
      if(alignment == this.verticalAlignment)
      {
         return undefined;
      }
      this.verticalAlignment = alignment;
      this.setViewPosition(this.getViewPosition());
   }
   function getHorizontalAlignment()
   {
      return this.horizontalAlignment;
   }
   function setHorizontalAlignment(alignment)
   {
      if(alignment == this.horizontalAlignment)
      {
         return undefined;
      }
      this.horizontalAlignment = alignment;
      this.setViewPosition(this.getViewPosition());
   }
   function setView(view)
   {
      if(this.view != view)
      {
         this.view = view;
         this.removeAll();
         if(view != null)
         {
            super.insert(-1,view);
         }
         this.fireStateChanged();
      }
   }
   function getView()
   {
      return this.view;
   }
   function setVerticalUnitIncrement(increment)
   {
      if(this.verticalUnitIncrement != increment)
      {
         this.verticalUnitIncrement = increment;
         this.fireStateChanged();
      }
   }
   function setVerticalBlockIncrement(increment)
   {
      if(this.verticalBlockIncrement != increment)
      {
         this.verticalBlockIncrement = increment;
         this.fireStateChanged();
      }
   }
   function setHorizontalUnitIncrement(increment)
   {
      if(this.horizontalUnitIncrement != increment)
      {
         this.horizontalUnitIncrement = increment;
         this.fireStateChanged();
      }
   }
   function setHorizontalBlockIncrement(increment)
   {
      if(this.horizontalBlockIncrement != increment)
      {
         this.horizontalBlockIncrement = increment;
         this.fireStateChanged();
      }
   }
   function append(com, constraints)
   {
      this.setView(com);
   }
   function insert(i, com, constraints)
   {
      this.setView(com);
   }
   function getVerticalUnitIncrement()
   {
      if(this.verticalUnitIncrement != undefined)
      {
         return this.verticalUnitIncrement;
      }
      return 1;
   }
   function getVerticalBlockIncrement()
   {
      if(this.verticalBlockIncrement != undefined)
      {
         return this.verticalBlockIncrement;
      }
      return this.getExtentSize().height - 1;
   }
   function getHorizontalUnitIncrement()
   {
      if(this.horizontalUnitIncrement != undefined)
      {
         return this.horizontalUnitIncrement;
      }
      return 1;
   }
   function getHorizontalBlockIncrement()
   {
      if(this.horizontalBlockIncrement != undefined)
      {
         return this.horizontalBlockIncrement;
      }
      return this.getExtentSize().width - 1;
   }
   function setViewportTestSize(s)
   {
      this.setSize(s);
   }
   function getExtentSize()
   {
      return this.getInsets().getInsideSize(this.getSize());
   }
   function getViewSize()
   {
      if(this.view == null)
      {
         return new org.aswing.geom.Dimension();
      }
      if(this.isTracksWidth() && this.isTracksHeight())
      {
         return this.getExtentSize();
      }
      var _loc2_ = this.view.getPreferredSize();
      var _loc3_ = this.getExtentSize();
      if(this.isTracksWidth())
      {
         _loc2_.width = _loc3_.width;
      }
      else if(this.isTracksHeight())
      {
         _loc2_.height = _loc3_.height;
      }
      return _loc2_;
   }
   function getViewPosition()
   {
      var _loc2_;
      var _loc3_;
      if(this.view != null)
      {
         _loc2_ = this.view.getLocation();
         _loc3_ = this.getInsets().getInsideBounds(this.getSize().getBounds());
         _loc2_.x = _loc3_.x - _loc2_.x;
         _loc2_.y = _loc3_.y - _loc2_.y;
         return _loc2_;
      }
      return null;
   }
   function setViewPosition(p)
   {
      this.restrictionViewPos(p);
      var _loc2_;
      if(!p.equals(this.getViewPosition()))
      {
         _loc2_ = this.getInsets().getInsideBounds(this.getSize().getBounds());
         this.view.setLocationImmediately(_loc2_.x - p.x,_loc2_.y - p.y);
         this.fireStateChanged();
      }
   }
   function scrollRectToVisible(contentRect)
   {
      this.setViewPosition(new org.aswing.geom.Point(contentRect.x,contentRect.y));
   }
   function scrollVertical(delta)
   {
      this.setViewPosition(this.getViewPosition().move(0,delta));
   }
   function scrollHorizontal(delta)
   {
      this.setViewPosition(this.getViewPosition().move(delta,0));
   }
   function scrollToBottomLeft()
   {
      this.setViewPosition(new org.aswing.geom.Point(0,1.7976931348623157e+308));
   }
   function scrollToBottomRight()
   {
      this.setViewPosition(new org.aswing.geom.Point(1.7976931348623157e+308,1.7976931348623157e+308));
   }
   function scrollToTopLeft()
   {
      this.setViewPosition(new org.aswing.geom.Point(0,0));
   }
   function scrollToTopRight()
   {
      this.setViewPosition(new org.aswing.geom.Point(1.7976931348623157e+308,0));
   }
   function restrictionViewPos(p)
   {
      var _loc4_ = this.getExtentSize();
      var _loc3_ = this.getViewSize();
      if(_loc4_.width < _loc3_.width)
      {
         p.x = Math.max(0,Math.min(_loc3_.width - _loc4_.width,p.x));
      }
      else if(_loc4_.width > _loc3_.width)
      {
         if(this.horizontalAlignment == CENTER)
         {
            p.x = (- (_loc4_.width - _loc3_.width)) / 2;
         }
         else if(this.horizontalAlignment == RIGHT)
         {
            p.x = - (_loc4_.width - _loc3_.width);
         }
         else
         {
            p.x = 0;
         }
      }
      else
      {
         p.x = 0;
      }
      if(_loc4_.height < _loc3_.height)
      {
         p.y = Math.max(0,Math.min(_loc3_.height - _loc4_.height,p.y));
      }
      else if(_loc4_.height > _loc3_.height)
      {
         if(this.verticalAlignment == CENTER)
         {
            p.y = (- (_loc4_.height - _loc3_.height)) / 2;
         }
         else if(this.verticalAlignment == BOTTOM)
         {
            p.y = - (_loc4_.height - _loc3_.height);
         }
         else
         {
            p.y = 0;
         }
      }
      else
      {
         p.y = 0;
      }
      return p;
   }
   function toViewCoordinatesSize(size)
   {
      return new org.aswing.geom.Dimension(size.width,size.height);
   }
   function toViewCoordinatesLocation(p)
   {
      return new org.aswing.geom.Point(p.x,p.y);
   }
   function toScreenCoordinatesSize(size)
   {
      return new org.aswing.geom.Dimension(size.width,size.height);
   }
   function toScreenCoordinatesLocation(p)
   {
      return new org.aswing.geom.Point(p.x,p.y);
   }
   function addChangeListener(func, obj)
   {
      return this.addEventListener(org.aswing.Component.ON_STATE_CHANGED,func,obj);
   }
   function getViewportPane()
   {
      return this;
   }
}
