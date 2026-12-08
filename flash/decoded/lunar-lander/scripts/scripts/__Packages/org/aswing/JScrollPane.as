class org.aswing.JScrollPane extends org.aswing.Container
{
   var addEventListener;
   var createEventObj;
   var dispatchEvent;
   var hScrollBar;
   var hsbPolicy;
   var remove;
   var revalidate;
   var scrollbarListener;
   var setName;
   var vScrollBar;
   var viewport;
   var vsbPolicy;
   static var ON_ADJUSTMENT_VALUE_CHANGED = "onAdjustmentValueChanged";
   static var ON_VIEWPORT_CHANGED = "onViewportChanged";
   static var SCROLLBAR_AS_NEEDED = 0;
   static var SCROLLBAR_NEVER = 1;
   static var SCROLLBAR_ALWAYS = 2;
   function JScrollPane(viewOrViewport, vsbPolicy, hsbPolicy)
   {
      super();
      this.setName("JScrollPane");
      if(vsbPolicy == undefined)
      {
         vsbPolicy = SCROLLBAR_AS_NEEDED;
      }
      if(hsbPolicy == undefined)
      {
         hsbPolicy = SCROLLBAR_AS_NEEDED;
      }
      this.vsbPolicy = vsbPolicy;
      this.hsbPolicy = hsbPolicy;
      this.scrollbarListener = new Object();
      this.scrollbarListener[org.aswing.JScrollBar.ON_ADJUSTMENT_VALUE_CHANGED] = org.aswing.util.Delegate.create(this,this.__onBarScroll);
      this.setVerticalScrollBar(new org.aswing.JScrollBar(org.aswing.JScrollBar.VERTICAL));
      this.setHorizontalScrollBar(new org.aswing.JScrollBar(org.aswing.JScrollBar.HORIZONTAL));
      if(viewOrViewport != null)
      {
         this.setView(viewOrViewport);
      }
      else
      {
         this.setViewport(new org.aswing.overflow.JViewport());
      }
      this.setLayout(new org.aswing.ScrollPaneLayout());
      this.updateUI();
   }
   function updateUI()
   {
      this.setUI(org.aswing.plaf.ScrollPaneUI(org.aswing.UIManager.getUI(this)));
   }
   function setUI(newUI)
   {
      super.setUI(newUI);
   }
   function getUIClassID()
   {
      return "ScrollPaneUI";
   }
   function getDefaultBasicUIClass()
   {
      return org.aswing.plaf.basic.BasicScrollPaneUI;
   }
   function setLayout(layout)
   {
      if(!(layout instanceof org.aswing.ScrollPaneLayout))
      {
         trace("Only on set ScrollPaneLayout to JScrollPane");
         throw new Error("Only on set ScrollPaneLayout to JScrollPane");
      }
      super.setLayout(layout);
   }
   function isValidateRoot()
   {
      return true;
   }
   function setView(viewOrViewport)
   {
      if(viewOrViewport instanceof org.aswing.Viewportable)
      {
         this.setViewport(org.aswing.Viewportable(viewOrViewport));
      }
      else if(viewOrViewport instanceof org.aswing.Component)
      {
         this.setViewportView(org.aswing.Component(viewOrViewport));
      }
   }
   function setViewportView(view)
   {
      var _loc2_ = org.aswing.overflow.JViewport(this.getViewport());
      if(_loc2_ != null)
      {
         _loc2_.setView(view);
      }
      else
      {
         this.setViewport(new org.aswing.overflow.JViewport(view));
      }
   }
   function getViewportView()
   {
      var _loc2_ = org.aswing.overflow.JViewport(this.getViewport());
      if(_loc2_ != null)
      {
         return _loc2_.getView();
      }
      return null;
   }
   function setViewport(vp)
   {
      var _loc5_;
      var _loc3_;
      if(this.viewport != vp)
      {
         _loc5_ = this.viewport;
         _loc3_ = vp;
         if(this.viewport != null)
         {
            this.remove(this.viewport.getViewportPane());
         }
         this.viewport = vp;
         if(this.viewport != null)
         {
            super.insert(-1,this.viewport.getViewportPane());
         }
         this.revalidate();
         this.dispatchEvent(this.createEventObj(ON_VIEWPORT_CHANGED,_loc5_,_loc3_));
      }
   }
   function getViewport()
   {
      return this.viewport;
   }
   function getVisibleRect()
   {
      return new org.aswing.geom.Rectangle(this.getHorizontalScrollBar().getValue(),this.getVerticalScrollBar().getValue(),this.getHorizontalScrollBar().getVisibleAmount(),this.getVerticalScrollBar().getVisibleAmount());
   }
   function addAdjustmentListener(func, obj)
   {
      return this.addEventListener(ON_ADJUSTMENT_VALUE_CHANGED,func,obj);
   }
   function __onBarScroll(scrollBar)
   {
      this.dispatchEvent(this.createEventObj(ON_ADJUSTMENT_VALUE_CHANGED,scrollBar));
   }
   function setHorizontalScrollBar(horizontalScrollBar)
   {
      if(this.hScrollBar != horizontalScrollBar)
      {
         this.hScrollBar.removeEventListener(this.scrollbarListener);
         this.remove(this.hScrollBar);
         this.hScrollBar = horizontalScrollBar;
         this.hScrollBar.setName("HorizontalScrollBar");
         super.insert(-1,this.hScrollBar);
         this.hScrollBar.addEventListener(this.scrollbarListener);
         this.revalidate();
      }
   }
   function getHorizontalScrollBar()
   {
      return this.hScrollBar;
   }
   function setHorizontalScrollBarPolicy(policy)
   {
      this.hsbPolicy = policy != undefined ? policy : SCROLLBAR_AS_NEEDED;
   }
   function getHorizontalScrollBarPolicy()
   {
      return this.hsbPolicy;
   }
   function setVerticalScrollBar(verticalScrollBar)
   {
      if(this.vScrollBar != verticalScrollBar)
      {
         this.vScrollBar.removeEventListener(this.scrollbarListener);
         this.remove(this.vScrollBar);
         this.vScrollBar = verticalScrollBar;
         this.vScrollBar.setName("verticalScrollBar");
         super.insert(-1,this.vScrollBar);
         this.vScrollBar.addEventListener(this.scrollbarListener);
         this.revalidate();
      }
   }
   function getVerticalScrollBar()
   {
      return this.vScrollBar;
   }
   function setVerticalScrollBarPolicy(policy)
   {
      this.vsbPolicy = policy != undefined ? policy : SCROLLBAR_AS_NEEDED;
   }
   function getVerticalScrollBarPolicy()
   {
      return this.vsbPolicy;
   }
   function append(com, constraints)
   {
      trace("Can not add comp to JScrollPane");
      throw new Error("Can not add comp to JScrollPane");
   }
   function insert(i, com, constraints)
   {
      trace("Can not add comp to JScrollPane");
      throw new Error("Can not add comp to JScrollPane");
   }
}
